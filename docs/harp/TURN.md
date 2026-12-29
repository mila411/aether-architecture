# The sign of the first deformation

[Harp](README.md) · [Question recorded before the sweep](TURN_PLAN.md) · [Two springs](DUET.md) · [All 264 pairs](turn.csv) · [Run](../../research/aether-harp/examples/harp_turn.rs) · [Check](../../tools/harp/turn.rs)

The second encounter can make the strip poorer and compress a new spring. It can also make the strip richer without compressing a single one.

## Pay nothing into the comparison

The [removal test](DUET.md) takes different amounts of energy with $q$ and $p$. Instead copy the whole road after the first drive. Turn over one coordinate at **every** site of the strip, both or neither. Keep the rest of the medium. The signs are interventions by the experimenter. A machine to perform the reversal is outside this calculation. The unmodified run is always retained.

Only do this when both $q$ and $-q$ clear the stop at every site. The [code](../../research/aether-harp/src/lib.rs) rejects a turn unless the entire strip qualifies. The generator checks the new coordinates, the binary64 energy density of each pair, both fields of elastic waves and the complete inventory including lamp and optical totals. Plane arrays are copied unchanged. The archived rows retain the aggregate checks and local values at the first early hit. They omit the full vector of energies.

At 64 sites per unit, copy at section 384, time 6. Each copy has energy $0.00021214110$ in the strip. Their second drives occupy ticks $[457,613)$. Follow them to time 48.

| Signs reversed | Work of second drive | First compression | Site if by time 10 | Peak pad energy through 10 | At 10 |
|---|---:|---:|---:|---:|---:|
| Neither | +0.000379504 | 600 | 50 | 0.00006594 | 0.00006594 |
| Extension | −0.000130339 | 1067 | — | 0 | 0 |
| Momentum | +0.000426899 | 513 | 127 | 0.00003462 | 0.00002274 |
| Both | −0.000038871 | 512 | 127 | 0.0000001193 | 0 |

Reversing both signs brings the rightmost site to the stop. Its local density increases from $0.000085739$ to $0.000206360$ by section 512. Elsewhere enough motion goes back into the skins for the **whole second drive** to have negative work. The extra springs have all relaxed by the reading at time 10. A reader looking then for a compressed pad and a reader summing the signed transfers would both miss a real engagement.

## Move the intervention

The entries give the work on the whole strip in millionths of the model's energy unit. The two columns on the right give sections. These are six counterfactual dates on one undriven interval at $n=64$.

| Time | Elastic share | Turn $q$ | Turn $p$ | First on turning $q$ | First on turning $p$ |
|---:|---:|---:|---:|---:|---:|
| 5.75 | 72.14% | −12.772 | +365.321 | 1064 | 505 |
| 6 | 79.43% | −130.339 | +426.899 | 1067 | 513 |
| 6.25 | 82.23% | −196.373 | +455.548 | 1063 | 525 |
| 6.5 | 80.12% | −191.335 | +453.483 | 1051 | 540 |
| 6.75 | 73.43% | −116.712 | +420.493 | 1032 | 557 |
| 7 | 63.17% | **+5.630** | +354.186 | 1016 | 578 |

A reversal of both coordinates commutes with free rotation. Its work and first section are invariant across the six cuts at each fixed resolution. Flipping one coordinate at different dates selects different phases. For a free oscillation the elastic share has twice the angular frequency. With $Z=E_{\rm elastic}-E_{\rm strip}/2$ and $\theta=2\arctan(\omega/(2n))$, successive quarter-unit samples obey $Z_{j+1}+Z_{j-1}=2\cos(n\theta/2)Z_j$. The independent reader checks all 44 interior samples. Of the six cuts, 6.25 maximizes the elastic share, minimizes the work on reversing $q$ and maximizes it on reversing $p$ on each mesh.

## Two questions with four answers

On eleven meshes and six cuts there are four copies per cut. Each has its own second drive, measured afresh. Even the end of the drive can move by a step. Repeated cuts of an untouched world are controls, not independent observations.

| Net work on the strip | First compression during drive two | First compression after time 10 |
|---|---:|---:|
| Positive | 132 · unchanged or $p$ | 11 · $q$ at 7 |
| Negative | 66 · both | 55 · $q$ earlier |

* In all 198 early cases the first selected site had density below 0.000111472 at the cut. The spring alone requires $\mu\omega^2 b^2/2=0.000177653$ to reach clearance. Its density at contact exceeded 0.000195724. Free rotation of the first payment could not do that job.
* Reversing either $p$ alone or both coordinates always selects the last site, $2n-1$. Their order at time 6 reverses on the coarsest mesh. They tie at 24 and 32. A one-step lead at 64 has little claim to universality.
* Turning $q$ alone delays first compression to between 15.8645 and 16.6875. All 66 eventually press. The $+5.630$ entry above is one of eleven cases in which the second drive pays and the early operation fails.

## What did the lamp see?

Compare each history with a harmonic copy carrying the **same sign change** and no stop. All 264 show a change of skin impulse and later of absorbed power and rotor spin. The latter two reach the lamp on the same section at a given grid, even when the press was delayed. Both roads empty by 48. The guarded lamp always ends with less spin. This statement uses two instruments side by side. Neither one has direct access to the other.

At 64 and time 6, `listen` speaks for the unchanged and momentum-only cases. Neither of the other two speaks, even though one compressed during the second drive and the other much later. [Try giving the source an internal reference](SPLIT.md).

~~~sh
h=target/release/harp
for turn in keep q p both
do
  "$h" run duet 10 64 "$turn"
done
"$h" run duet 17 64 q
~~~
