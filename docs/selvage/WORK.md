# A load that can forget the names of its exits

[Selvage](README.md) · [Operate the loads](index.html#work) · [Material](../../research/aether-selvage/src/load.rs) · [First arrivals](meters.csv)

## A failed machine

The [straight free plate](MECHANICS.md#can-a-better-initial-division-help) has more than one unit of work available at the two exits and cannot complete a unit at either, even with the best initial division. Reducing the individual price to 3/4 would make B finish in **both** nominal trials at zero offset. The exit would say nothing about the sign change in the incoming pulse.

There is another difference. Measure the distance S travelled by the pair of matched ends together in their four-dimensional displacement space and the work W they have absorbed.

~~~text
v = |Y′|                  S′ = v                  W′ = v² .
~~~

At S = 6, W is 1.17886 for the level question and 0.89805 for the reversed one. At W = 1 the distances are 4.46027 and 7.75140. Both readings use all the early light. Neither needs the time of the last ray. A reader making this comparison is still given two calibrated marks. Can the material itself put the slow expenditure somewhere different?

## Build a second termination

Replace the two spatially separate shafts with two resistances on a common four-component motion. The old one-turn experiment and this one are alternative uses of the same light. Each resistance opposes Y′. Give the material a speed scale h = 1/8. If P = |Y′|² then

~~~text
F_fast = −Y′ P/(P+h²)             F_slow = −Y′ h²/(P+h²)
P_fast = P²/(P+h²)                P_slow = P h²/(P+h²) .
~~~

The sum of forces is −Y′ at every speed, including zero. The contact keeps its exact matched traction. Each term absorbs a nonnegative power. A matched transducer turns that expenditure into shaft motion. This law is isotropic in the four coordinates. Changing the initial α cannot change **either** work history. It does not require a measurement of α, an equal pair of flights, a reference sign, an episode detector or an outside clock edge.

We supply a common motion for the resistances, a nonlinear response and a price of 3/4 per complete stroke. These are new design decisions, selected after trying different scales. There is no resetting of fractions between preparation and inquiry. With the old price of one, neither new load reaches a mark in either nominal free trial. At price 3/4 and a locked Whorl plate the early light alone has already bought a fast stroke at 7.933, before any inquiry can arrive. The free plate spends enough of the early light to avoid that answer.

| Free, h = 1/8, before paying to report | Fast | Slow | First local mark |
| --- | ---: | ---: | --- |
| Closed stroke only | 0.53945 | 0.09303 | none |
| Clipped stroke only | 0.70313 | 0.73948 | none |
| Level | 0.91268 | 0.55016 | fast at 23.967 |
| Reversed | 0.66051 | 0.80142 | slow at 421.173 |

Both signs of the old spin give the same answers. This apparatus can respond to the form of the inquiry and loses the old parity operation. It has a constitutive speed scale even though it has no timing input.

## Pay for an observable event

A report that merely materialized at a threshold would give an outside reader a free channel. Here a second matched guide from each transducer gets a fraction c/(p+c) of its power from birth, where p is the mechanical price and c the desired optical cost per full stroke. The mechanical fraction is p/(p+c). Each partial stroke sends light too. The total resistance stays fixed. The lamp emits throughout the motion and never tests for completion.

Let Pᵣ be the optical power on one report guide at emission coordinate s. Its receiver begins one unit away on a stationary base. It is a matched, massless sliding end with mobility m = 4. There is no reflection there. With v its speed in receiver time and x its extension,

~~~text
v = m (1−v) Pᵣ                v = m Pᵣ/(1+m Pᵣ)
dx/ds = m Pᵣ                  t_received = s + 1 + x
heat per ds = v Pᵣ             received load per ds = (1−v) Pᵣ .
~~~

The optical receiver sees a position. It reaches x = mc when the source has spent c in light and p in local work. This requires a calibrated position mark. At a positive c the receipt reaches the other end 1+4c after the local event. The [reader](../../research/aether-selvage/src/experiment.rs) interpolates the remote position with the actual retarded coordinate using only the emitted share. An independent test compares that age with the local mark. With c = 0 there is no optical evidence. The two report lines are separate and never mix. We do not use them on translating platforms.

| Cost c | Level | Reversed |
| --- | --- | --- |
| 0 | fast, no receipt | slow, no receipt |
| 1/32 | fast at 27.767, received 28.892 | slow at 559.061, received 560.186 |
| 1/16 | fast at 32.259, received 33.509 | no stroke |
| 1/8 | fast at 48.052, received 49.552 | no stroke |

At cost 1/16 the reversed slow shaft has received 0.739771 by 1,536. Even without the numerical margin less than 0.000077 is available to both loads. The slow report has already consumed 0.061648 of a required 0.0625. Writing the evidence of completion prevents the completion itself. The light of the attempt still arrives.

## A conventional listener

Feed the previous [Ebb client](../../research/aether-ebb/src/client.rs) a W for a remote mark and one independent T at age 60. Ebb cannot see which load moved. At cost 1/32 the level wire is W T and Ebb records original then wait. Reversing the field gives T W and the sole real completion is called a duplicate after a decision to copy. At cost 1/16 the reversed wire contains T alone. This wire can also follow a real local turn whose reporting cost was set to zero.

The [12 process records](delivery.csv) compare the in-memory replay and the two native executables. The first process derives notices from the receiver extensions. The second knows only W and T. The tick, ideal conversion of the position mark to a symbol and transport over a pipe are supplied to this outside experiment. No timeout feeds back, and no copied service is started.

## Where the new operation fails

* **Initial twist.** At cost 1/32, all 17 sampled twists of the free plate route the level inquiry to fast. For the reversal, 15 yield slow and two yield nothing. These two have β = −7π/16 and −6π/16. The [map](map.csv) gives the symmetric range of possible individual works for any initial divider angle. The joined loads do not need that angle.
* **Speed scale.** For [17 choices of h](transfer.csv) the reversal at 0.085 goes to fast. From 0.090 through 0.115 it goes nowhere. From 0.120 through 0.165 it goes to slow. Level stops at 0.165. At 0.140 the clipped past alone can pay slow. In the separate one-unit installation the same old stroke alone can complete A on the damped plate started at α = π/4, β = 0. The clocks and names on a receipt cannot make it a new request.
* **Cost of a witness.** Leave the inquiry at 1/8 and attach Whorl's [angular witness](../whorl/DARK.md#charge-the-bearing) from birth. Radius 0.0025 costs about 0.02530 units on the first mount and moves the paid reversed turn from 559.06 to 1,126.53. Radius 0.005 costs about 0.09419 and loses the turn. This changes the preparation too. [Measure the loss](witness.csv).
* **Amplitude.** Level at 1/8 pays fast. At 1/16 neither finishes. At 1/32 slow finishes. Even a successful stroke does not identify the original profile with unknown strength. The reversed 1/32 case remains open at 4,096 and finishes near 4,450. A damped setting that was open at 1,536 finishes near 1,596. The [later cuts](later.csv) show how sensitive the age of a nearly stalled shaft is to resolution. We make no claim of an unbounded waiting-time law for this new device.

The useful operation is conditional. It needs the common contact, a calibrated friction law and a certain range of source strengths. What would still be possible if the two halves never occupied the same place at the same time?
