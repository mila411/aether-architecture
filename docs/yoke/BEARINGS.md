# Cross the bearing constants

[Initial controls](SILENCE.md) · [Original questions](PROTOCOL.md)

## Follow-up after the silent arm

The first three settings change inertia and resistance together. A shutter that never closes through the cut might close later. A spring almost twenty times as rich as the shutter price was still in the apparatus.

* Keep the silent left report, a fixed report path and a separate clock. Cross each of I and μ in {0.01, 0.001, 0.0001} with the other. Include the old diagonal. In each cell send the spring light either to the left shaft or to a separate load. Keep the right load separate. Compare the right records, closures, power crossing to the left, the cost through the front of any stroke and the fate of the job.
* Run the characteristic solver at n = 512, 2,048 and 4,096. Check the connected arm again by the medium-time calculation at 2,048 and 4,096. Keep the energy shutter, numerical margin 0.00001 and cut at 16. A missing event needs a budget argument.
* If both shutters are still open, suppose one of them will eventually close. Neither spring can contribute to that **first** closure. Give the better funded hand every other remaining store. Can the release be excluded even though there is more than enough energy in the apparatus?

This is a small factorial comparison chosen after the diagonal runs. The spacing between material settings is a factor of ten. It cannot locate a critical point.

## What the nine settings do

[Change one constant at a time](index.html#isolation) · [Paired outcomes](bearings.csv) · [Second integration](bearing_check.csv) · [Plan before the cross](https://github.com/mila411/aether-architecture/commit/bfd8eb6c1450b1bd37ab1e14fd9c7ef811c4cedd)

The table gives the right closure and the left stroke, in that order, on the connected arm at n = 2,048. The left transmitter pays for a report but none of that light reaches the joint. The right integrates its own return.

| Inertia ↓ / Resistance → | 0.01 | 0.001 | 0.0001 |
| --- | --- | --- | --- |
| 0.01 | Stuck | Stuck | Stuck |
| 0.001 | Stuck | 8.429100 → 9.239207 | 8.379608 → 9.234490 |
| 0.0001 | Stuck | 8.286508 → 9.197177 | 8.184799 → Short |

**Stuck** means neither energy shutter can close under this supply. **Short** means the right releases the spring and the left still cannot afford a stroke. Switch the incoming spring light to a separate absorber on the left and all three completed jobs become short. Every setting gives the same right record on both connections at every sample on all three grids. The records differ across settings.

At inertia 0.0001 reduce the resistance from 0.001 to 0.0001. The brake loss falls from 0.00067119 to 0.00011167. The spring work reaching the left falls too, from 0.00110995 to 0.00033397. The earlier shutter stops collection sooner and the wave is divided differently. Saving loss in the brake does not promise a saving at one particular outlet. At all three paid strokes, the spring field has already spent more than 0.00001 on the bearing through the last relevant front.

### A spring cannot issue its own permission

Assume the drives and the passive laws in [the silent experiment](SILENCE.md) and no further supply. If neither shutter has closed, a future first closure needs power from outside both catches. Let

~~~text
F = unused bridge bound + light in all legs + slide strain + spin .
~~~

Every future deposit into a report absorber is irreversible. If max(dose on left, dose on right) + F + 0.00001 is below 0.0095, neither shutter can close first. Simultaneous closure would require each of them to reach the same threshold before any spring release and is excluded too. There is no other source in the spring mode. The zero slider and dark incoming spring waves give an identically dark spring output for any rotation. Both springs remain in the energy account. Neither can help complete the job.

At I = μ = 0.01, **0.17298058** sits in a spring. The larger absorbed dose is 0.00667408. F is only **0.000001803**. Across the five stuck cells and three grids even the largest sum before the margin stays below 0.00769. The [first conservative estimate](https://github.com/mila411/aether-architecture/blob/c3282da344fcc604d7d4e835b92a815bbc1c55e3/docs/yoke/isolation.csv) counted the captured energy as available and left the connected `mute` job open. The new argument changes the verdict while keeping all measured dates and energies. It applies only to a shutter that requires energy. An arbitrarily slow motion can accumulate displacement at very little cost.

### Two integrations

[Marching by fronts](../../research/aether-yoke/src/transport.rs) and [marching in medium time](../../research/aether-yoke/examples/audit.rs) agree on the presence of a right closure and left stroke in every connected cell checked. At n = 4,096 the largest absolute differences in closure time, stroke time and retained left work are below 0.000039, 0.000036 and 0.00000065. Both use the Shuttle drive. The second calculation checks the dynamics through the cut. The argument about the future additionally assumes continued passivity and uses the first calculation’s remaining stores.
