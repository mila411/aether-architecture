# Which world is moving?

[Selvage](README.md) · [Change the apparatus](index.html#wind) · [Moving pairs](twins.csv) · [Receiver](READER.md)

## What the experiment can ask

In the opening and §1 of [Einstein's 1905 paper](https://sites.pitt.edu/~jdnorton/teaching/HPS_0410/chapters_June_6_2024/origins_pathway/On-the_electrodynamics/index.html) stationary and moving systems, the propagation of light, rods, clocks and the meaning of time enter the question together. Here we leave an explicit medium time and a unit wave speed. We prescribe the motion of the source supports and the contact base. Their rest lengths, inertias and local material laws are unchanged. No contraction, time transformation or velocity-dependent retuning is applied to a moving instrument.

Our question is narrower. Can a stationary instrument with **different** lengths and resistances pass for the moving instrument? First try to match an entire calibration record. Then send a field that makes the bearings turn. Repeat each comparison from rest. These are separately prepared worlds. We grant the laboratory identical source profiles at the two launches in each pair. The new comparison does not solve for the motion of a translating Whorl rotor. Its two velocities are prepared boundary data.

## Two incoming directions

Let the platform translate at U along the first guide. The opposite directions see u = U and u = −U respectively. On one guide put A = 1−u, rest length L, relative extension x, relative speed w = x′, end velocity v = u+w and source speed profile e. The launch coordinate s belongs to the moving source. The profile is a transverse displacement rate per unit source time.

~~~text
s = t − (L+x)/A              k = s′ = (1−v)/A
f = e(s)/A                   a = k e(s)
P = (1−v)|f|²                R = |d|²/(1+v)
w = m(P+R)                   v = u + w .
~~~

The incoming energy crossing the end per unit source coordinate is |e|²/A. A source prescribing the same displacement rate at a different velocity pays a different travelling energy. The contact transfers u(P+R) to its support and dissipates w(P+R) in the moving slider. Negative support work supplies energy. The contact [balance](MECHANICS.md#a-local-law) now reads

~~~text
Σ P = Σ [ R + u(P+R) + w(P+R) ] + μ Σ (j′)² + K′ + |Y′|² .
~~~

The equivalent positive balance places Σ A P on the left and replaces R + u(P+R) on the right by (1+u)R. Consequently the work still possible at the outputs is bounded above by **unused source work plus K**. Indeed A P dt = |e(s)|² ds, even for an advancing end. The moving source supports, rigid zero-size linkage and retirement of the returns to separate dumps remain outside this closure. The lab-frame columns in [twins](twins.csv) include signed support work. Keeping the stationary bookkeeping would have silently charged the wrong source.

In the [contact solver](../../research/aether-selvage/src/law.rs) the quadratic in w is

~~~text
(1+mI)w² + [1+u(1+2mI)]w − m[(1−u²)I + |d|²] = 0
I = |e|²/A² .
~~~

Here I is a guide intensity. The implementation evaluates the nonnegative root with a separate branch for a negative linear coefficient. It rejects v ≥ 1.

## Make the entire first signal agree

Divide the slider law by A. Define j = m/A², D = |d|².

~~~text
1−k = j [ k |e|² + A D/(2−A k) ] .
~~~

The launch starts at −L/A. Choose a **stationary twin** with length L/A and mobility j on each guide. When D is zero the launch rates in the two instruments obey the same equation and have the same starts. The full signed output histories agree whenever the rest of the mechanics is the same and this zero-return condition holds throughout. If both mobilities are zero the same argument works even when the guide returns carry energy. In that case k = 1. The free bearings can move identically while the travelling reflections cost different amounts.

Take U = 1/4, lengths (1,1), mobilities (1,1), μ = 0.04 and both bearings free from zero. The twin has U = 0, lengths (4/3, 4/5), mobilities (16/9, 16/25). Send the crossed rectangular fields. Every displacement and force on one arm stays perpendicular to those on the other. Both driving moments vanish, even during unequal illumination. The two received speeds are k = 9/25 and 25/41 for durations 1/k. Each speed squared integrated over that duration gives k. Thus the entire pair of signed output fields agrees. A third instrument at rest with the **original** material instead receives 1/2 and 1/2.

Knowing that the materials are identical and that the sources are calibrated would already be useful evidence. Our twin removes that information. Its longitudinal extensions, incident energy and support work are accessible to a better equipped laboratory.

## The reflected term

At a common k the difference between the return coefficients in the moving and stationary equations is

~~~text
A/(2−A k) − 1/(2−k) = −2u / [(2−A k)(2−k)] .
~~~

A rotation of the linkage now changes the comparison twice. It affects the instantaneous mixture and launches a return. The stress of that return affects which later parts of the two fields will meet. The earlier retuning generally fails. This algebra alone does not guarantee a change in a job. We tested for one.

| Positive level trial, cut 384 | Work A | Work B | First unit at B |
| --- | ---: | ---: | ---: |
| Moving | 0.346969 | **1.019536** | 74.2517 |
| Stationary twin | 0.383556 | 0.986079 | absent |
| Original material at rest | 0.570595 | 0.809212 | absent |
| Bearings held, moving | 0.647037 | 0.981303 | absent |
| Bearings held, twin | 0.647037 | 0.981303 | absent |
| Paths fixed, moving | 0.337871 | 1.139278 | 40.1344 |
| Paths fixed, twin | 0.337871 | 1.139278 | 40.1344 |

The moving case has signed support work −0.012228 and sends 0.138877 back towards the dumps. The twin has less than 0.00000141 work left for **both** outlets. This leaves a shortfall far larger than the differences between the [refinements](refine.csv). A separate [output-coordinate program](../../tools/selvage_audit.rs) gives the same decisions. The one-unit crossings here are local. No free optical announcement follows.

A reader at B can witness a positive event. The bound excluding the other turn belongs to an auditor who knows the source. A quiet terminal with no such knowledge cannot certify absence from the mere passage of a finite interval. The reversed query finishes at neither rig despite different fractional totals.

## How far the inference goes

The comparison distinguishes two specified preparations. It establishes neither a unique reconstruction among all media nor invariance under a boost. A transverse rotation, a compensating change of the apparatus and a uniform translation have different effects. In particular the built-in time and response law leave a place for the translation to appear. The [next reader](READER.md) can sometimes estimate it without being given the lengths, drags or clock rate. A change of light can defeat even that reader.
