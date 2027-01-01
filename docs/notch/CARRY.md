# A record as a moving support

Construction 47 · [Notch](README.md) · [Drive a second body](index.html#carry) · [Rules fixed before fitting](SETTING.md)

Suppose the next mechanism needs a displacement and a supply of motion. It can take both from a changed shape without deciding whose account of the past to believe. Give it mass, elasticity and thermal motion too.

The mass Z hangs from a support at λx. It has been there the whole time. The same spring that draws Z towards a new resting position pulls back on x. A change in x can drive the output. Z can also move first. No power supply reads a bit and actuates a motor.

## Two uses of a displacement

The [score](../../research/aether-notch/src/carry.rs) lives outside the machine. It asks for four units of agreement, including both endpoints. The recorder is confined in one outer well. Z lies at least λb from zero on that side. F is below its mark at every sampled endpoint of the stretch. An output gain of at least T in the spring and its mass since release at the end of such a stretch makes a **carrier**. We call that instant a purchase. A **strict sequence** additionally requires an initially interior F and Z, a visit before the first ridge, that ridge before the first output mark and only one ridge crossing through purchase. Ties fail. See [the precise order](SETTING.md).

We selected setting 120 of [192](fit.csv) on 16 warm seeds, with score 46. Fourteen written copies carried, eight in strict order. No blank carried. The recorder has mass 4, distance to a ridge 1.125 and lever 0.75. The output has mass 16 and ratio 0.5. Both springs have unit stiffness. The masses, score and four-unit interval are design choices.

## The reserved 512

Use seeds 8192 through 8703. Start each matched family with the same thermal motion and a recorder conditioned on a confined middle. Like and opposite launches add 20 along two different optical directions. The radial control adds 20 by lengthening the pre-existing vector of all old chamber coordinates. It changes neither added pair. Calling it heat denotes this particular energy control.

| Treatment | F arrives | Any ridge | Output alone | Carrier | Strict | Active at end |
|---|---:|---:|---:|---:|---:|---:|
| Blank | 24 | 13 | 80 | 5 | 0 | 1 |
| Like light | 479 | 453 | 455 | 409 | 152 | 49 |
| Opposite light | 23 | 10 | 82 | 5 | 0 | 1 |
| Radial control | 116 | 88 | 143 | 74 | 14 | 18 |
| Like, middle only | 476 | 0 | 108 | 0 | 0 | 0 |
| Like, output uncoupled | 248 | 173 | — | — | — | — |
| Like, both masses disconnected from F | 512 | 0 | 35 | 0 | 0 | 0 |

[All controls](loads.csv) retain both local strains and scaled speeds. The output-only check keeps just the signed Z excursion for four units and the output energy gain. It drops all information from F and the recorder. When λ is zero the location of the output mark is undefined and the score is disabled. A middle-only spring cannot pass a test that requires an outer well. The more informative comparison there is the energy delivered to Z.

The mean final output gain under like light is 0.31347. Relative to the matched blank it is **+0.31545** with paired standard error 0.01558. The same difference for opposite light is +0.00134 with standard error 0.00100. These are averages over these preparations. A gain can be returned. Of 409 carriers under like light, 408 cease to qualify at least once after their first purchase. Forty-five have given back their entire gain by time 128. Thirty-one start with Z already outside. A fixed-date observation can give a very different result from a laboratory watching for the first success.

## After the last visit

The preregistered score allows energy gained before a change of well. After looking at the results, repeat the like and blank trials beside a copy having only the middle well. At the first purchase compare the output with its own energy at the end of the first ridge tick. Compare it again with the middle-only output at that **same purchase tick**. The two copies had identical states at all earlier endpoints before the ridge. No second mass is installed or reset for this comparison.

All 152 strict sequences gain at least T after the ridge. Of these 144 also exceed the simultaneous control by T. Separately, 18 of 152 have their **last** swept visit in the entire experiment before the first ridge. The intersection gives **16 of 512**. Their output kinetic gains after the ridge also exceed T. This last test uses knowledge of the future through time 128. It cannot be run by the machine itself. [Secondary comparisons](after.csv)

For seed 8230, F first arrives at 3079. Its final endpoint visit is 3104 and the final split move touching the mark is in tick 3105. The first ridge is crossed at 3259. Z reaches its mark at 3453. At 3581 its gain since release is 0.843534, including 0.657067 since the ridge. The control trails by 0.799544. The output has gained 0.704132 in kinetic energy since the ridge, offset in part by a decrease of spring energy. The word *since* matters. The first gain of T dates to tick 864. The final purchase test survives all twenty clock and ordering choices here. This one trajectory is an illustration selected after the test.

## The return path

Attach Z to the written recorder. Against the same apparatus with λ = 0 this addition makes 236 endpoint visits appear and removes five. The selected **cold** like writing now yields a strict sequence at 3482. Without output coupling even the swept peak stays below 0.595.

In [seed 8635](relay.csv), uncoupled Z allows F to visit. Coupled Z receives 0.879562 by tick 1930 while F misses the mark throughout the default run. Four of the twenty step and order combinations reproduce the miss. All four use the original rate of 32. This is a particularly fragile example. In **blank** 8487 the output moves first, a ridge is crossed at 3030 and the purchase occurs at 3249 with no visit. That combination of a purchase and a miss survives all twenty settings. Three blank carriers also pass both negative tests on the default grid.

The record can set something else in motion even when the thing it seems to record never happened. A downstream body may exploit the motion. It cannot read a causal certificate from the fact that it has moved.
