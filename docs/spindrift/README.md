# Spindrift · Work that stays in the world

[Open the room](index.html) · [Research note](../notes/ETHER_SPINDRIFT.md) · [Material law](FIELD.md) · [Processes](PROCESS.md) · [Four paid layers](CONE.md)

**Start with [Flight](index.html#flight).** One dose pays at site 0, then at 16, then at 0 again. Select *Last return to heat*. The material still arrives, but the last launch disappears. In [Receipt](index.html#receipt) compare 32 jobs with none. At the next contact even the heat agrees. In [Distance](index.html#distance) change the eight supplies and watch the point at which a collision stops leading to work.

Spindrift is Construction 11. [Foam](../foam/README.md) is preserved. Both are models of an invented medium. A paid job now binds one dose of loose matter into two moving halves. Nothing carries a receipt. The laboratory keeps measurements outside the medium. A finite guide, common phases of the integration step and a law for binding and breaking matter are supplied.

## Run a world

From the repository root, with stable Rust and the research workspace present, run

```sh
cargo build --release --locked --offline -p aether-spindrift -j 1 --bin spindrift --example soundings
target/release/spindrift demo
cargo test --locked --offline -p aether-spindrift -j 1 -- --test-threads=1
```

The demonstration lights sites 32 and 64. At step 7 the line reports a deposit of eight parts at 48 **by step 8**. Line 8 reports the launch. There was no loose stock at 48. The two direct dependencies are the existing [Foam](../../research/aether-foam/src/lib.rs) and [Shoal](../../research/aether-shoal/src/lib.rs) crates. The solver, observer and verifiers use safe Rust.

### Send your own light

`spindrift ring SIZE HOPS SINE STOCK` accepts 3 through 4096 sites, 1 through 8 quarter-site flights per optical contact and a signed sine in [−1, 1]. Substitute `pass` for the sine to allow crossings without capture. Give a comma-separated list of sites, one dose per entry including repeats. Use `-` for an empty world. All sites are numbered from zero.

Each line supplies one front. Enter `.` for darkness or triples `site signed-amplitude connected`. A negative amplitude switches faces. Use a finite magnitude up to 64 and a load flag of 0 or 1. Each site occurs at most once per line. All unspecified loads remain connected with no incoming light on this step. End of input stops the bench.

```sh
printf '%s\n' '0 4 1' . . . . . . . . | target/release/spindrift ring 32 8 0.5 0
printf '%s\n' '0 4 1' . . . . . . . . | target/release/spindrift ring 32 8 0 0
```

Only the first run pays at 16. Each output gives sites that paid now, then (site, parts) deposited by the following step, loose and flying parts, mechanical energy and heat after transport. Eight parts weigh one dose. A pair in flight has four parts on each side. The price is 0.125 even when speed changes.

### Read a separation

`read` shows sites and stocks. `count` receives a prepared sheet and the lamp settings. It reports observed work at each layer, all parts received since the previous layer, and work between layers. No closed-form answer enters these two commands. Give a binary word of length 2 through 64. The first character occupies slot zero. There is one dose for a 1 and none for a 0. Every slot gets the same flash. All light ends after the first contact.

```sh
target/release/spindrift read 10100000 clear
target/release/spindrift count 11011000 lean
target/release/spindrift count 11100100 lean
```

At lag ten the last two commands report 8 and 0 received parts. Neither pays at that lag. The [measured separation rule](CONE.md) has a limited range. Some larger words can outlast the carriers.

| Setting | Pitch | Amplitude | Spreading | Sine |
| --- | ---: | ---: | ---: | ---: |
| `clear` | 12 | 4 | 0 | 1/2 |
| `lean` | 12 | 16 | 0 | 1/8 |
| `mist` | 12 | 32 | 1/4096 | 1/2 |
| `bare` | 32 | 4 | 1/8 | 1/2 |

### Ask what could have happened

```sh
target/release/spindrift record 11011000 | target/release/spindrift recover
target/release/spindrift record 0000010010100001011 | target/release/spindrift recover
target/release/spindrift record 0000010100100001101 | target/release/spindrift recover
```

The recorder uses the clear sheet with pitch four, for 4 through 19 input slots. It sends a single line with two space-separated strings. Each digit uses base 32 (0 through 9, then a through v). The first string counts opposing pairs that dissolved at layers 1 through N + 4. The second gives final piles in doses at 2N half-slots, starting from the least sequence over all rotations and both orientations. The source word and the paid count stay out of the pipe.

`recover` consumes this line and reports every compatible shape, using one representative per rotation and reflection class. It uses the [discrete prediction](../../research/aether-spindrift/src/readout.rs). The first command returns 00011011. The last two feed identical records into separate readers. Each reader prints both words. A successful recovery is conditional on the preparation, including the absence of pre-existing flight.

## Reproduce all 16 tables

[Recorded source](https://github.com/mila411/aether-architecture/tree/7bd5ad135327e2e9aa1041e2826e25a29c3550b6/research/aether-spindrift) · [Trials](../../research/aether-spindrift/examples/soundings.rs) · [Independent checks](../../tools/check_spindrift.rs) · [Room projection](../../tools/spindrift_room.rs)

Run the build above, then use an empty directory. The archive contains 76,911 rows recorded with rustc 1.89.0 on aarch64-apple-darwin. No network or GPU is needed. The process control uses three real child processes and one clean replacement. The parent waits for every worker.

```sh
set -eu
out="$(mktemp -d)"
for name in flights witness returns delayed focus meetings swaps masks \
    blind separation tracks visibility remains reread horizon
do
    target/release/examples/soundings "$name" > "$out/$name.csv"
done
target/release/spindrift processes > "$out/processes.csv"
target/release/spindrift local > "$out/inline"
cmp "$out/processes.csv" "$out/inline"
rustc --edition 2021 -O -D warnings tools/check_spindrift.rs -o "$out/check"
"$out/check" "$out"
rustc --edition 2021 -D warnings tools/spindrift_room.rs -o "$out/room"
"$out/room" --check
```

Strict checking compares every field and every file byte before independently checking physical relations and the inverse census. For diagnosis on a different floating-point implementation, `"$out/check" --relations "$out"` runs the selected checks without certifying byte reproduction. Report a difference even if the relations hold. The room reads embedded projections only. To update them after reviewing new archived rows, run `"$out/room" > "$out/index.html"` and inspect that copy before replacing the source page. Direct redirection over the source would destroy the template.

## How to read the measurements

Contact t uses the arriving field and loose stock. The launch happens on that row. A deposit on row t affects contact t + 1. `flights`, `meetings` and `processes` list the resulting stocks at the end of the row. `tracks` includes stocks on both sides. Parts are eighths of a dose unless explicitly converted. A missing time or position is −1, a missing conditional offer is zero. `error` is an absolute energy residual, generally the maximum so far. Inputs, kinetic stocks, heat, escaping energy and the launch price all use the same energy units. The [field law](FIELD.md) explains why the price is never added twice.

| Record | Preparation and reading |
| --- | --- |
| [flights](flights.csv) | 13 single-source histories through contact 80. `distributed` gives one dose to every site, otherwise only site 0 has a dose. `offer` is at site 16. `cold` removes wave motion at 1. `foam` restores immediate surplus. `pass` and `free` disable collisions. `ceiling` bounds the next offer in darkness. |
| [witness](witness.csv) | Same light in both worlds. Disconnect the second world's loads at 0 only. Signed optical gaps include reflection. Component and heat differences are maximum absolute gaps. `loose_diff` sums absolute differences. `flight_diff` counts unequal flight cells. `active_equal` excludes heat. `state_equal` compares the whole retained Rust state using numerical equality. |
| [returns](returns.csv) | A single dose across the ring. Size, speed, spreading and amplitude vary. Launches through 128. The gaps count contacts between landing and the next launch. Thermal and matched offers apply at the instant of the corresponding landing after identical earlier motion. Use them as immediate controls only when the gap is zero. `doses_landed` counts deposited dose equivalents. |
| [delayed](delayed.csv) | 32 sites, one or two doses at 0. Four separate trajectories per row. Run through 96 or until after the first landing with no further payment possible. `again` and the three alternative times are the first post-flash jobs. Alternative peaks concern eligible sites up to that action. `ceiling` takes the largest final bound over the four runs. |
| [focus](focus.csv) | 192 sites. Paired lamps move towards 96. `m` is the number of scheduled pairs. `early` counts other launches before the target opportunity. `dose` is available stock, `landed` newly deposited parts. `formula` predicts the resting case. `incremental` uses an alternative reconstruction on the same incoming pair. |
| [meetings](meetings.csv) | 22 preparations of a 96-site sheet. `here` means a launch at 48. `loaded` is the loose stock there before illumination. `primary` counts paid events under a lamp. `cold` drains the wave after the first illumination. [Setup code](../../research/aether-spindrift/src/bench.rs) lists all controls. |
| [swaps](swaps.csv) | Equal total initial mass and energy. `paid` and `prepared` are the two per-contact launch counts. Compare every retained site, stream and emitted component. |
| [masks](masks.csv) | All eight-bit words under 15 preparations. Slot j corresponds to bit j starting at the least significant bit. `want` uses the original contiguous-run prediction. `actual` records work at the translated locations. `other` includes launches outside the observation grid. |
| [blind](blind.csv) | Fresh sizes 5, 7, 9 and 10 with pitches 12, 20, 16 and 8. All input words through layer N. `want` now uses the separation prediction. |
| [separation](separation.csv) | Eight slots at pitch 12 under eight drives. `hit` is the impact mask for the arriving layer, `ready` is available stock, `paid` is the launch mask. `min_offer` and `max_offer` are over actual impacts. At zero there was no incoming flight. `extra` counts off-grid payments since the previous observation. |
| [tracks](tracks.csv) | Local records for the time maps. `right` and `left` count flying halves in the site's four flight cells. `v` and `strain` describe the internal modes. `sink` and `brake` switch only at the second landing. `silence_sink` uses a thermal return throughout. |
| [visibility](visibility.csv) | Three drives at pitch four. All words of lengths 4 through 12. Views count distinct time series of paid or dissolved pairs, and terminal stock shapes, modulo rotation and reflection for spatial patterns. `combined` uses both time series and the stock. |
| [remains](remains.csv) | One representative per input shape, sizes 4 through 16. `pattern` is the integer representation with the first site printed on the left. Sequences and final stock use one base-32 digit per value. `query` encodes the canonical binary mask of new payments after a uniform amplitude-4 probe at every site. The probe supplies new energy. |
| [reread](reread.csv) | Two 14-place inputs with exactly aligned final stocks. `wait` gives the probe contact and `offset` counts from that contact. `rest` moves all remaining motion into heat just before the probe. `first_site` is the first different payment on this row. The two site offers are zero if none differed. |
| [horizon](horizon.csv) | Count distinct joint records from 4 until the first collision between classes. `simulated` counts full wave replays in this check. The remaining classes use the [proved projection](CONE.md). |
| [processes](processes.csv) | Forty-three [three-strip trials](PROCESS.md), including one clean replacement. Flight and mass use parts. Middle equality covers the history of the per-round local transactions. |
