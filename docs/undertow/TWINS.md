# The clock itself agrees

[Take the decision](index.html#clock) · [Local exchange](CONTACT.md) · [Test](../../research/aether-undertow/tests/mouth.rs)

With Ebb’s A and B the [contact](contact.csv) at 4½ can send a single tick in both worlds, then a job only in B. Watching the duration or energy of the tick would distinguish them. Can even the physical state of the clock agree?

## Two preparations of one period

Set L = 16. On [0,8] draw four unit triangles of half-width one. Their centres are 1, 3, 5 and 7. Reflect evenly around zero. At every position S² = D².

| Launch | 1 | 3 | 5 | 7 | Total energy |
| --- | ---: | ---: | ---: | ---: | ---: |
| S | +1 | −1 | +1 | −1 | 8/3 |
| D | +1 | +1 | −1 | −1 | 8/3 |

At zero put a clock operating above 11/20, a load below −1/8, and initially zero excitation in both output polarizations. A completed opening must transfer at least 1/16 net to deliver a letter. The sum of the three motions continues through every contact. All dates below follow from the transport of that sum.

For t ≤ 8, tU(0,t) is the area from zero to t. Both preparations are nonnegative in this reading. They agree through two. The only positive opening starts and ends at

```text
(29 − √41)/20  ≈ 1.12984379
(29 + √41)/20  ≈ 1.77015621
```

On [1,2] the area is 1−(2−t)²/2. The next hump in D matters. On [2,3] its mean is at most ½. On [3,4] the area is 2−(4−t)²/2, giving a maximum mean 4−√12 < 0.55. After four the area never exceeds two. For S its magnitude never exceeds one.

Throughout this opening every incoming direction samples a distance less than two. They are **the same signed motions**, at the same times. Integrating the incoming energy flux gives a common transfer of 107√41/8000 ≈ 0.08564179. For example, the primitive on this opening is 1/(3t)+t−t²/3+t³/24. The clock can pay. Its whole circulating motion agrees thereafter. The positive port never opens again.

## The common present

At eight the aggregate light vanishes at every phase. Each unlabelled velocity histogram is uniform on [−1,1], giving a local energy of 1/6. In each world the identical clock subset has been removed from the same distribution. The load is still empty. Thus even the joint distribution of the three signed polarizations at each phase agrees when the direction is withheld.

There is a useful distinction. At x = 1 the clock component has mean about +0.001678. The clear component is its negative. Both individual means agree between worlds and the sum is dark. The squared sum and the sum of squares answer different questions. [Per-channel cuts](routed.csv)

Direction already exposes a difference. At x = 0, ⟨c² f⟩ in S minus D is 2(25−9)/8³ = 1/16. At x = 4 the signed flux gap is −1/4. An observer with the earlier optical record could also tell. At x = 0 and t = 4 it saw zero in S and ½ in D. The equality covers the present projections and the whole paid clock record. [Which instruments can tell?](SIGHT.md)

## The first difference depends on the instrument

At 8+s for 0 < s ≤ ½ the signed light difference S−D at x = 3 is 2s(1−s/2)/(8+s). At the port, U remains identical **through ten**. Away from the port, even a reader without an origin can distinguish the integrated optical energies,

```text
∫ (K_D − K_S) dx = 8s⁵ / [15(8+s)²].
```

To see the fifth power, discard the complete turn. The remaining average has half-width s and multiplier s/(8+s). Only intervals within s of a zero separating adjacent triangles can contribute a difference in squared amplitude. For signed neighbouring heights a,b and distance z from the zero the unscaled mean is

```text
[a(s−z)² + b(s+z)²] / (4s)         |z| ≤ s.
```

Only the cross product a b can change. Its contribution to the energy difference after integration and scaling is Δ(ab) s⁵/[15(8+s)²]. D has six equal-sign joins and S has two. Summing gives eight. [Computing the difference](ACCURACY.md) can be harder than computing either energy.

## A job with no second launch

For 8 < t < 16, tU at the port is minus the earlier area at 16−t. The negative threshold is unreachable for S because 1/t < 1/8. D opens just once, on

```text
10 + (1+√33)/8 < t < 12 + (√65−1)/8.
```

The area bound 2/t rules out every later work episode beyond 16. No redirected motion can circuit the ring before this opening closes. Even the subinterval [11,12] transfers at least (25/3)(1/11−1/12) = 25/396 > 1/16 since the integral of y D(y)² from zero to ten is 50/3. The whole transfer is 0.1704204682. [Timings](flows.csv) · [Comparison of the three fields](twins.csv)

The old [Ebb standby](../../research/aether-ebb/src/client.rs) runs unchanged. It receives one letter per paid closing, with no date, direction, application identifier or silence marker. The [parent](../../research/aether-undertow/examples/clients.rs) requires a reply with the pipe open. Closing input cannot create a tick.

| Rule | S receives T | D receives T then W |
| --- | --- | --- |
| Act on the first tick | copy | copy, duplicate |
| Wait for two | wait | wait, original |
| Never take over | wait | wait, original |

The parent already knows the whole run. Only the recipient faces the decision. In the S run a missing original is a property of the law with a proven bound. It does not follow from a client timing out. This is a single-request convention with an external receiver. [Native records](wires.csv)
