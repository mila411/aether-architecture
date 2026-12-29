# A fixed roof

[Protocol](PROTOCOL.md) · [Calibration program](../../research/aether-witness/examples/witness_calibrate.rs)

Run only the two calibration roads, with a high ceiling. The same one-way lip releases the spring at $x=0.01$. At 64 sites per unit the two releases fall in the same section, 1536. The section label belongs to the bench.

| Spring history | Bench change | Energy leaving the lip |
|---|---:|---:|
| Lifted after compression | 686 | 0.00026682266062109055 |
| Fitted after the gap closed | 728 | 0.00026692936531377490 |

Set $H=\sqrt{(E_1+E_2)/k}=0.03652916731650427$, with $k=0.4$. The roof divides the two energies with only about $5.34\times10^{-8}$ on either side. The high stop gets the throw if it reaches that height. Require positive impact energy to put a contact on the wire. A grazing touch can retain strain but cannot send a message.

~~~sh
cargo run --release --locked --offline -j 1 -p aether-witness --example witness_calibrate
~~~

This freezes the single-pointer and shared-pointer geometry before the other Witness runs. Both the detector and the lamp are calibrated parts. Harp supplied ample prior knowledge of the small optical difference.
