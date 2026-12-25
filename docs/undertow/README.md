# Undertow

**What did the dark keep?** · Independent construction 18 · [Open the observatory](https://mila411.github.io/aether-architecture/undertow/) · [Offline file](index.html) · [Field note](../notes/ETHER_UNDERTOW.md) · [Plan](PROTOCOL.md) · [Rust](../../research/aether-undertow/)

[Ebb](../ebb/README.md) allowed a shock to lose motion irreversibly. We keep Ebb as a control and start again from the same two initial shapes. This time every unit of excitation stays in a periodic medium. The light is an angular average. A zero average leaves the material free to move.

| What the reader gets | What it misses | How to try it |
| --- | --- | --- |
| A whole dark field and the signed distribution of motion at every point | The order across directions. At six one world has 23/540 of optical energy and the other has zero. | [Flight](index.html#frame) · [Proof](FIELD.md) |
| Every moving direction and the local energy in a second material | One stationary sign. At twice the age of that frame the two amplitudes have opposite signs and unequal magnitudes. | [Exchange](index.html#exchange) · [Two preparations](EXCHANGE.md) |
| The same physical tick in two histories | Whether the original job can still happen. Taking over makes a duplicate in just one history. | [Standby](index.html#clock) · [Derivation](TWINS.md) |
| A pressure trace that the clock leaves unchanged | The share that the clock takes out of the next job. One launch can pay twice without the clock. | [Operate a contact](index.html#work) · [Account](CONTACT.md) |
| The same dark frame and initially idle loads everywhere | Where a rotor will start to move. A load that reacts back on the wave can spoil a later blackout. | [Rotors](index.html#rotor) · [Continuum and mesh](ROTOR.md) |

These are experiments in a family of related materials. The same complete state evolving under the same law has the same future. We use *internal* for unresolved excitation. No equilibrium temperature, conversion of an equilibrium heat bath into work or permanent outside record follows from the calculation.

## Pass one present to a second process

Run from the root of the research workspace with the default Cargo target directory. The example needs the two binaries beside the `examples` directory. The local Ebb library is this crate’s only development dependency. The builds below need no network, service or third-party crate.

```sh
cargo build --release --offline --locked -j 1 -p aether-ebb --bin ebb
cargo build --release --offline --locked -j 1 -p aether-undertow --bin undertow --example undertow_measure
bin=target/release/undertow
"$bin" demo
"$bin" capture A | "$bin" resume 7 0.5
"$bin" capture B | "$bin" resume 7 0.5
"$bin" capture A | "$bin" resume 7 0.5 0
```

`capture` sends only signed numbers at the first full dark frame. The receiving process knows a cell spacing, the angular ordering and the next flight length. The first two readings at seven are 0.181818… and 0.238636…. The final command repeats column zero across space before resuming. All columns still contain the original distribution. Light stays zero indefinitely.

## Make a decision

```sh
"$bin" send S 0 0.55 0.125 0.0625 | target/release/ebb standby 1
"$bin" send D 0 0.55 0.125 0.0625 | target/release/ebb standby 1
"$bin" send P 2 off 0.0625 0.03125 | target/release/ebb standby never
"$bin" send P 2 0.4 0.0625 0.03125 | target/release/ebb standby never
"$bin" port P 2 off 0.0625
```

`send` accepts a launch, position, positive clock threshold or `off`, magnitude of the negative working threshold and minimum net transfer. Each line is a T or a W. S and D both cause `copy`. D alone adds `duplicate`. The last pair of pipes give `original` followed by `duplicate` and `wait` followed by `original`. The laboratory can also inspect gross and returned energy with `port`. Its closing account goes to standard error. The [process experiment](../../research/aether-undertow/examples/clients.rs) withholds the next letter and the end of input until the current answer arrives.

## Change the law

```sh
"$bin" frame P 2 6
"$bin" draw 2 6 0 1 0 1 0 -1 0 -1
"$bin" bend A 7 15.707963267948966 0.4
"$bin" rotor 1 16 64 12
for past in cold prepared
do
  "$bin" exchange "$past" critical 1
  "$bin" exchange "$past" critical 2
done
"$bin" exchange cold 0.5 1
```

* `frame` and `draw` take an observation point and an age. Supply the launch name first or put 2 to 512 unit-spaced knot values of your own after the age. The last knot connects to the first. The outputs are **local densities and fluxes**. `demo` also prints whole-circle integrals.
* `bend` adds a constant angular rate. The example makes one full turn. See [what happens when the rates disagree](RETURN.md).
* `rotor` takes the sign of the principal wave, direction count, steps per unit time and mechanical frequency. It prints a sampled trace of a separate spatial solve.
* `exchange` uses one harmonic with stationary local motion. Its final argument is elapsed time in multiples of the **cold** first trough date for the selected coupling. The two histories use exactly the same critical coupling. At 1 compare the moving channels and the signs of `local_rate`. At 2 compare the light. The prepared launch spends correlations at the outset.

## Reproduce all 28 tables

The archive contains **8,328 data rows**. The two extra process controls below stay in temporary text files. The archive was measured with Rust 1.89.0 on `aarch64-apple-darwin`. A bitwise replay is stricter than agreement of observables. Treat a failed comparison as a question about the calculation, platform or build. See [accuracy and retained failures](ACCURACY.md).

Build both binaries and the example as above. In a POSIX shell run the following block in a subshell. Keep the scratch directory for comparison.

```sh
(
  set -eu
  cargo test --release --offline --locked -j 1 -p aether-undertow -p aether-ebb -- --test-threads=1
  fresh="$(mktemp -d)"
  printf '%s\n' "$fresh"
  measure=target/release/examples/undertow_measure
  for name in launches field bridge restart histogram finite aperture powers weight \
      flows contact coherent geometry clock surface wires passages rotors convergence \
      locations twins routed curves spread sphere separation aliases exchange
  do
    "$measure" "$name" > "$fresh/$name.csv"
  done
  "$measure" inline > "$fresh/local.txt"
  "$measure" direct > "$fresh/through.txt"
  cmp "$fresh/local.txt" "$fresh/wires.csv"
  cmp "$fresh/through.txt" "$fresh/passages.csv"
  rustc --edition 2021 -D warnings tools/check_undertow.rs -o "$fresh/check"
  rustc --edition 2021 -D warnings tools/undertow_room.rs -o "$fresh/room"
  "$fresh/check" "$fresh"
  "$fresh/room" --check
)
```

With no argument the [independent verifier](../../tools/check_undertow.rs) checks the archived files alone. With a directory it also requires exactly the same CSV filenames and bytes. The [room tool](../../tools/undertow_room.rs) compares 18 selected views with the data embedded in the [single HTML file](index.html). Its `--write` option replaces only that data block. Work in a disposable copy when trying different measurements.

## Map of the measurements

| Record | Contents |
| --- | --- |
| [Launches](launches.csv) · [Full cuts](field.csv) · [Bridge](bridge.csv) | Six polygons, forty optical samples per frame, site readings, integrated energies and comparison with the old entropy law |
| [Distribution](histogram.csv) · [Restarts](restart.csv) · [Fresh process](passages.csv) | Local moments, direction-sensitive flux, continuation from triangles and the copied-column intervention |
| [Finite comb](finite.csv) · [Angular weight](weight.csv) | A return date supplied by resolution and a law with no second rise |
| [Turns](curves.csv) · [Rate spread](spread.csv) · [Sphere](sphere.csv) | A complete material return, loss of that return for one harmonic, and direct surface integration |
| [Local aperture](aperture.csv) · [Higher zeros](powers.csv) · [Halvings](separation.csv) | How much a [reader](SIGHT.md) can distinguish and how subtracting totals can change the sign |
| [Contact](contact.csv) · [Transfers](flows.csv) · [Aligned current](coherent.csv) · [Ray test](geometry.csv) | Energy by channel, each opening, the constant component of its flux and an independent ray trace |
| [Position](surface.csv) · [Clock](clock.csv) · [Channels](routed.csv) · [Matched pair](twins.csv) · [Processes](wires.csv) | Sensitivity to the contact, clock threshold and price, and decisions by live and replacement receivers |
| [Rotor runs](rotors.csv) · [Map](locations.csv) · [Refinement](convergence.csv) · [Aliases](aliases.csv) | Five material settings, responding patches, energy drift, reversal and the free control at matching resolution |
| [Exchange](exchange.csv) | Four couplings, a fifth prepared history and independent reconstruction of signed light and flux |

The [stage index](../notes/README.md) keeps earlier failures available. The [roadmap](../../ROADMAP.md) asks which assumption to remove next.
