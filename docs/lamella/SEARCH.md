# Where the result breaks

[Lamella](README.md) · [Original questions](PROTOCOL.md) · [Resolution control](index.html#mesh) · [Tables](TABLES.md)

The first choices came from [Stylus row 3327](../stylus/RING.md). We fixed the two questions [before running the new contact](https://github.com/mila411/aether-architecture/blob/518ddf21f52da29f1645990e352abc12cfd68e1e/docs/lamella/PROTOCOL.md). Every selection below is exploratory. The rows overlap, some revisit the same trajectories, and the material searches were informed by earlier runs. They are deterministic interventions.

## What counts as a read?

Start counting at the earliest possible unequal arrival $N=1704q+1$. Require equal measuring flights, unequal input, an outgoing difference, a difference at the receiver after flight, positive work, then a plastic increment of the receiving pad. Allow events on the same update. Both input shoes must remain strictly inside their force limits from $N$ through the write. The write must precede their next plastic slip. This test charges for a plastic change of material state even if it later reverses. It is stricter than detecting a nonzero force in a debugger.

The `fresh` subset also excludes any earlier plastic slip of either observed layer. In these scans all the fresh pairs stay free of input slip through the end. On the remaining positive rows the surfaces yielded earlier and arrested. A bonded pickup responds to motion inside the detector. The face pickup transmits changes in elastic strain directly while the slider is stuck.

| [Rust experiments](../../research/aether-lamella/examples/) | Pairs | Read | Fresh | Prevent | Induce |
|---|---:|---:|---:|---:|---:|
| [Face](face.csv) | 1,920 | 1,512 | 0 | 1 | 0 |
| [Bond](bond.csv) | 1,920 | 1,493 | 0 | 0 | 0 |
| [Raise the force cap](strength.csv) | 1,728 | 1,599 | 918 | 0 | 0 |
| [Also let all shoes deform](shoes.csv) | 1,728 | 1,628 | 942 | 0 | 0 |
| [First two stiffness ranges](window.csv) | 483 | 483 | 0 | 39 | 0 |
| [Firm, all shoes compliant](firm.csv) | 238 | 238 | 0 | 27 | 0 |
| [Soft, high force cap](soft.csv) | 1,920 | 1,920 | 1,920 | 0 | 18 |
| [Loads and preparations](trials.csv) | 686 | 369 | 191 | 72 | 102 |
| [Longer runs](after.csv) | 54 | 54 | 22 | 8 | 10 |
| [Only shear varies at each mesh and duration](shear.csv) | 356 | 356 | 73 | 24 | 22 |

Prevention and induction concern the original hands. They do **not** require the pad to slip. [The control](REACTION.md) compares the live instrument and a locked copy with all the same measuring strands. The zero entries in the first searches are part of the result.

## The first success failed

The face and bond searches at $q=4$ span the three mass fractions 1/8, 1/4, 1/2, bond and contact stiffnesses 8, 32, 128, 512, bond viscosities 1/32 and 1/4, impedances 1/32, 1/8, 1/2, 2, 8 and lengths 1, 2, 4, 7 in units of 1/64. All keep the old ideal dry hand and upstream shoes. Only [face row 366](face.csv) prevented a recovery. Its locked peak reached 1.00019910 marks. Its mobile peak stopped at 0.99957056.

This `edge` contact has a 1/8 mass fraction, bond 128, viscosity 1/32, shear 32, impedance 1/8 and length 2. At $q=2$ neither peak gets there. At $q=8$ both exceed 1.03 marks. The claimed loss of a recovery in this example survives only on the original grid. The suppressed peak itself can still be seen.

We followed the larger peak changes near face row 1513. [Window](window.csv) varies shear from 15 to 17 by eighths and 32 to 48 by ones. A group of crossings appeared at 39–42 on the finer meshes **with the old dry supports**. Changing the other shoes to finite elasticity moved the group out of that range. The next two [ranges](firm.csv) were 9–11 in eighths and 55–71 in ones. For the [soft scan](soft.csv) we also varied the bond, impedance and length. The two scans use different force caps.

## One material change

Take the fully compliant apparatus. The two observed surfaces and the third station all use the **same** shear stiffness $K_s$. Vary only that number between trials. Keep the yield force at $1.5\theta$ everywhere on the three surfaces, the original strikes, the 1/2 mass split, the bond of 32, viscosity 1/4, impedance 2 and measuring arms of length 1/64. Compare both terminations anew at each setting. This removes the 32-fold change in the yield limit between the named `soft` and `firm` examples.

The following are [later absolute peaks of hand 1](shear.csv) through time 192. Each left value is locked, each right value live. All four current hand bands are fixed by the [remaining energy test](energy.csv) in each of these fourteen pairs.

| $q$ | $K_s=3/16$ | Result | $K_s=61$ | Result |
|---:|---:|---|---:|---|
| 2 | 0.937861 → 0.991435 | Neither | 0.981193 → 0.978818 | No initial mark |
| 4 | 0.972142 → 1.041111 | Induced | 1.000643 → 0.998034 | No initial mark |
| 8 | 0.971939 → 1.045879 | Induced | 1.002217 → 0.999350 | No initial mark |
| 16 | 0.971624 → 1.047890 | Induced | 1.001753 → 0.998593 | Prevented |
| 32 | 0.972001 → 1.049509 | Induced | 1.001634 → 0.998277 | Prevented |
| 64 | 0.972438 → 1.050591 | Induced | 1.001716 → 0.998247 | Prevented |
| 128 | 0.972723 → 1.051204 | Induced | 1.001756 → 0.998231 | Prevented |

At $q=8$ the firm initial excursion reaches only 0.999331 marks. Counting the later crossing alone would turn a first entry into a fictitious recovery.

Through time 32 every integer from 59 through 63 tested positive for prevention on each of the four finest meshes. The two sampled values 3/16 and 13/64 gave induction there. At 59 on $q=16$ the live peak is already 0.99999863. These observations identify sampled settings. They do not establish continuous intervals, a continuum limit or insensitivity to the inherited one-mark definition. Changing shear changes the preparation of the hands too. Only the two terminal choices **within** each material comparison share an identical early history.

~~~sh
cargo build --release --offline --locked -p aether-lamella -j 1
target/release/lamella run k=0.1875 16
target/release/lamella run k=61 16
target/release/lamella run k=61 8
~~~
