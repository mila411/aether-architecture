# Cradle · Let the blind part move

[Chamber](MODEL.md) · [Design recorded before warming F](SETTING.md) · [Midpoint replay](index.html#bridge) · [What survives the wait](index.html#waiting)

The hand cannot say which receiver paid. Give that defect a job. Can the pair carry a large disturbance without passing it on, and at the same time deliver the motion they share to a third warm body?

## What is built

Hang F, a unit mass, on a spring of stiffness κ from the midpoint of U and V. F pulls on each support with half the force it feels, in the opposite direction. The scaled extension is `f = √κ (z − (y_U + y_V)/2)`. Include its momentum and spring in the thermal preparation. Throughout this note

~~~text
E_F = (f² + v_F²)/2
W_F = E_F(end) − E_F(start)
mark = |f| ≥ 1 at a tick endpoint
~~~

A mark therefore requires at least half a unit in the spring alone. A mark, energy on F and work delivered to F are three different measurements. The mark is an external observation. The spring does nothing special at one.

Write the pair's scaled variables as the sum and difference divided by √2. The port changes both link strains equally. F also pulls equally. In the difference mode the two strains and speeds reduce to a single strain and speed rotating at frequency 2. Each receiver half step turns that mode through h radians. The other moves leave it alone. Its energy stays in the pair and its history drops out of the remaining equations. Nothing upstream has to be linear for this argument. Equal receiver links and the midpoint matter.

This leaves two ways for a movement to go unnoticed. The common forcing at B vanishes for an opposite optical writing on the symmetric linear line. A difference motion applied directly to U and V is invisible even when the outside line changes its law. [Two asymmetric springs](MIXING.md) separate the two tests.

## Choose once, then warm every component

For each of [eleven candidate springs](tuning.csv), start at zero background and deposit 20 in the like end velocities. Take the mean of E_F at every tick endpoint from 32 through 128. The best sampled κ is **1/2** with a mean of **0.478196**. A unit spring gives 0.309946. The first maximum for the chosen spring falls at tick 3,142, time 98.1875. The cold energy there is 1.288760, of which 1.288684 sits in the spring.

Use that stiffness and time on 32,768 new warm preparations at energy 20. No object is exchanged at the moment of reading. The table reports the change in energy since release, including the spring, and counts at the chosen date. Each row uses the same thermal directions.

| Preparation | Mean W_F | Standard error | Mean kinetic change | W_F > 0 | Mark |
|---|---:|---:|---:|---:|---:|
| Unwritten | +0.000452 | 0.000630 | +0.000904 | 16,383 | 22 |
| Unwritten at 40 | +0.000904 | 0.001260 | +0.001809 | 16,383 | 464 |
| Like ends | +1.288651 | 0.002566 | +0.001006 | 32,757 | 32,255 |
| Opposite ends | +0.000452 | 0.000630 | +0.000904 | 16,383 | 22 |
| A alone | +0.644535 | 0.001896 | +0.000961 | 32,436 | 22,433 |
| Rock U against V | +0.000452 | 0.000630 | +0.000904 | 16,383 | 22 |
| Like ends and rock the pair | +1.288651 | 0.002566 | +0.001006 | 32,757 | 32,255 |
| Push U and V together | +2.776988 | 0.003583 | +2.596140 | 32,768 | 2,812 |
| Interior only, at age 32 then wait 98.1875 | +0.382397 | 0.001547 | −0.000673 | 31,027 | 11,040 |

Each push adds 20. The combined test adds 40. The interior-only test keeps the [fixed impulse and projection](EQUILIBRIUM.md#what-can-the-past-still-pay). At equilibrium the two coordinates of F take a fraction of the energy distributed as Beta(1,234) on the 470-dimensional sphere. Thus `Pr(E_F ≥ 1/2) = (1 − 1/(2E))²³⁴` at any fixed date. This is the pair column `half` in [the full results](selectivity.csv). Counting the spring alone gives the smaller column `spring`.

**The two disturbances can coexist.** In [seed 0](follower.csv) the extra push raises relative energy from 0.110792 to 20.110792. Across 4,096 steps the peak change in either scaled coordinate of F against like light alone is under `1.4 × 10⁻¹⁴`. At time 128, F has received 5.995908 and paid back 5.873101. Its net is +0.122807. Its energy previously reached 0.775820 at time 55.5625. The energy returned to the supports remains in the chamber.

**The construction can be spoiled.** Move the attachment from half to 55% at U. Rocking the pair now gives +0.022345 against its own unwritten +0.000434. At 100% the result is +0.417117 against +0.000741. Shortening C by eight internal masses admits opposite light (+0.072317) and weakens like light (+0.257070). A unit spring delivers +0.350755 for like light on the original line at the chosen time. With the tuned spring, reversing the two road passes gives +1.285117 and refining to 128 ticks per unit gives +1.292255. [Single histories](returns.csv) · [All ten rigs](selectivity.csv)

## Give up the appointment

Watch every tick endpoint from 0 to 128 inclusive in 4,096 preparations. Include springs already above the mark at release. A second visit requires at least one intervening sample below the mark. All trajectories run to the end.

| Preparation | At release | Ever marked | More than once | Marked at 128 | Less work at the end than at the first mark |
|---|---:|---:|---:|---:|---:|
| Blank | 2 | 151 | 83 | 2 | 144 |
| Blank at 40 | 65 | 1,504 | 1,167 | 81 | 1,355 |
| Like | 2 | 4,085 | 4,063 | 23 | 2,922 |
| Opposite | 2 | 151 | 83 | 2 | 144 |
| Aged blank | 4 | 135 | 78 | 2 | 130 |
| Interior only | 4 | 4,020 | 3,957 | 2 | 3,942 |

Relative to the aged blank, keeping the old interior creates **3,895** first visits and removes **10**. Of the 4,020 marked chambers, 4,018 are below the mark at the end. Eight were net payers at their first mark. An eventually marked spring does not certify a prior writing. [All windows](excursions.csv) · [First visits by date](waiting.csv)

A tempting accounting rule is to report the first mark, or the end if none comes. On the unwritten warm line this gives mean work **+0.013494 ± 0.001901** against **+0.001077 ± 0.001713** at the common end (one standard error). The rule selects high spring energies. It changes which observation the laboratory saves. There is no mechanism to hold that value or extract it repeatedly. The motion is autonomous. The receipt is still in our notebook.
