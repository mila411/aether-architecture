# One bond carries both light and a clock

[Research note](../notes/ETHER_DILEMMA.md) · [Constitutive law](../../research/aether-sea/src/shear.rs) · [Laboratory](../../research/aether-sea/src/lab/dilemma.rs)

Run commands at the repository root. Only the Unix process experiments require the ability to launch peers over local sockets. Read the historical controls before changing the material parameters.

```sh
cargo build --release --offline --locked -p aether-sea -j 1
s=target/release/sea
"$s" dilemma limit 0.25 4 8 10 0.5 0.69
"$s" dilemma trial 0.25 4 2 0.000002
```

| Archive | What to inspect |
| --- | --- |
| [Overview](overview.csv) | Five material laws and three preparations apiece |
| [Limit](limit.csv) · [modes](modes.csv) · [pulses](pulses.csv) | Linear bound, lattice dispersion, arrivals and transmitted work |
| [Bodies](bodies.csv) · [slow motion](slow.csv) · [scale](scale.csv) | Translation relative to stillness and scaling at fixed impedance |
| [Lifetime](lifetime.csv) · [refined](lifetime_fine.csv) | Localization and rotation over long waits |
| [Windows](windows.csv) · [echo](echo.csv) | Removal of a partner, no light, no coupling and a source that answers itself |
| [Peers](peers.csv) | Delays, boundary exchange and time steps |
| [Shared](joint.csv) · [separate](split.csv) · [inspection](inspect.csv) | Process traces and the effect of the law used when restarting from bare state |

For all 15 commands see [the reproduction section](../notes/ETHER_DILEMMA.md#run). Empty fields include failed observations. A second excursion of a clock does not certify a remote reply.
