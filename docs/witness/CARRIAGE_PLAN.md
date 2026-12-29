# Can a second spring put the roof in reach?

[First plan](PROTOCOL.md) · [Fixed roof](CALIBRATION.md) · [Observed misses](votes.csv)

This is a **second design**, after seeing the first results. Only grids 56, 64 and 72 put the fixed roof between the two classes on the nominal road. On every nominal grid the throw energy on both early roads lay below that on both other roads. Its scale moved with the grid. We cannot select a new stop by asking which grid we inhabit.

## Let the reference move the roof

Install a second, lighter carriage, with coordinate $y$ and velocity $u$. While the main pointer is on its seat, couple the carriage to the reference rotors. Use $m_y=1/8000$, $k_y=g=0.002$, $c=0.001$,

$$m_y\dot u=gR-k_y y-c u,\qquad 2\dot R=-g u.$$

Use midpoint work including $hc\bar u^2$. Test the light switch on the loaded shafts. At rest under a steady drive $y=R$. The carriage can be late. When the pointer leaves its seat, mechanically clamp the carriage, dissipate its residual kinetic energy and hold its actual strain. No sampling appointment. Try the carriage step on either side of the pointer step. In the reverse order clamp when the pointer leaves, before moving the carriage on that interval.

Put the roof at $H_b + 2.75\max(0,y-0.32)$. The offset keeps the roof beyond the lip when the carriage is still. Why 2.75? Near [Harp's score](../harp/SPLIT.md), at constant score, $dT/dR=(3\sqrt{R^2+T^2}-R)/T\approx4.45$. The work over a small travel $s$ then changes roughly as $s(4.45-0.45)dR$. To compensate, try $dH/dy\approx 0.04/(0.4 H)\approx2.74$. This estimate ignores changes to the incoming torque during release. Round to a fixed lever ratio. The device never evaluates the score.

Set the base height for equal and opposite energy margins on `once` and `late` at 64 only. Keep the lever, gap and masses as stated. Also park a roof at a fixed height calibrated on the same **loaded** throws while leaving the moving carriage and its costs in place. This separates paying for the carriage from letting its position do something. Keep the earlier fixed results, even if the new trial works better.

## New roads

Repeat the 71 known settings. Reserve four new nominal grids at 264, 288, 320 and 384. Also test signed spatial imbalance of 0.001 and 0.01 at 96 and 192, using Harp's mirrored sampling. Keep the launch dose and tap fixed. Report whether the original operation still qualifies separately from whether a pointer answers it. Do not change the law or the roof to fit these twelve settings. Inspect loss of distinguishability at the optical boundary, as well as faults in the instrument. These are selected interventions, with no sampling interpretation.
