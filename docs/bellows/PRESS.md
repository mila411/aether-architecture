# The press that works after the light leaves

[Bellows](README.md) · [Inside the mirror](index.html#light) · [Change the path](index.html#copy) · [Rust](../../research/aether-bellows/src/press.rs)

## A machine with no request for a reading

Two faces, a spring and a recessed load share one compression. Use the [reader](ORDER.md#the-observers-record) with period $2\tau$. Attach the [one-way load](MEDIUM.md#paying-for-work) directly between its faces. The output is energy transferred to this resistance. The moving parts never know the gap or the number of arrivals. There is no timer, interval estimate, counter, test for overlap or stored permission to fire.

Fix the recess at $0.95\times10^{-6}$ and $\gamma=10^8$. The [single-arm controls](single.csv) send one ray of energy $E$ or $2E$ from the right. Both fall short. At zero damping, peak compression is $0.749\times10^{-6}$ or $0.826\times10^{-6}$ respectively. Neither has enough internal energy left to reach the load. Two opposed rays of $E$ each sometimes do.

| Initial length gap in $c\tau$ | Work through $8\tau$, no damping | Work, $\zeta=0.05$ | Work, $\zeta=0.2$ |
|---:|---:|---:|---:|
| 0 | 1.83544e−7 | 4.83810e−8 | 7.19441e−9 |
| 0.5 | 8.19760e−9 | 7.90407e−10 | 0 |
| 1 | 0 | 0 | 0 |
| 1.5 | 6.09927e−9 | 0 | 0 |
| 2 | 1.72257e−7 | 1.56935e−8 | 0 |
| 3 | 0 | 0 | 0 |
| 4 | 1.38426e−7 | 2.44040e−9 | 0 |

[press.csv](press.csv) gives all 65 spacings per depth and damping ratio. The response at 2 and 4 occurs across gaps in the light. The spring brings the first push back into phase. At 1 and 3 the second push almost cancels the relative motion. The internal energy left in both undamped misses lies below the barrier. Stronger damping removes the distant responses. The first and last rays do not leave equal observation time before the fixed cut in every preparation.

The spring therefore compares a separation to its own return, with ambiguity across periods. A working press cannot certify simultaneity or an arrival count. The experiment supplies a balanced pair, a rest preparation and a material time scale. Neither an external clock reading nor the laboratory's comparison is fed into the load.

## Two identical replies

Set $g=1.5$, no damping. Give the second press a deeper recess of $1.25\times10^{-6}$. Keep every other initial condition fixed. The strongest compression through final release is only $0.748725\times10^{-6}$. Neither load has yet exerted a force. Both optical histories must therefore agree up to release, and then both rays are free. They cannot carry a later difference back to a receiver.

| Event or reading | Shallow | Deep |
|---|---:|---:|
| Right receiver sees light | 1.499799 τ | 1.499799 τ |
| Last ray leaves the press | 2.498878 τ | 2.498878 τ |
| Power first becomes available | 2.604302 τ | unreachable |
| Left receiver sees light | 2.997659 τ | 2.997659 τ |
| Energy to left | 0.000244228599258 | 0.000244228599258 |
| Energy to right | 0.000243751904933 | 0.000243751904933 |
| Work through 4 τ | 2.220845e−9 | 0 |

[after.csv](after.csv) repeats both trials at four resolutions. The table uses 1,024 steps per $\tau$ before subdivision. The command line uses 256, which changes the last digits of both replies together. The two outward taps are fixed at $\pm c\tau/2$. They pass the rays without taking their energy. Their dates follow from the ray coordinates on the section where both rays have just become free. [breath.csv](breath.csv) records the motion through the later output. Neither observer sees the depth, the tap clock, the compression or the power meter.

At final release write $q_r$ and $v_r$ for the relative displacement and velocity. The next unloaded swing has amplitude

$$
A=\sqrt{q_r^2+(v_r/\omega)^2}=1.05773245\times10^{-6}.
$$

Until the load engages, the swing is a free sinusoid. Here both $q_r$ and $v_r$ are positive. For the shallower depth $a$ its first crossing after release takes

$$
\Delta t=\frac{\arcsin(a/A)-\operatorname{atan2}(q_r,v_r/\omega)}{\omega}.
$$

For the deeper load $A<a$. No later undriven swing can reach it. The difference is in unobserved material. This experiment does not give different futures to identical full states. Even exact dates at the two taps fail to reveal a force which had not acted when the rays left. A known load or another probe would change the information available.

## The standby

At $4\tau$ the external client has both energies. It knows the reference input energy. It treats a missing amount of at least $2^{-21}$ as a work receipt `W`. A smaller deficit produces `T`. The existing [Ebb standby](../../research/aether-ebb/src/client.rs) with threshold one keeps the original on `W` and requests a copy on `T`. This bin width is a choice of detector. The energy deficit also pays for motion and damping.

The [process trial](../../research/aether-bellows/examples/bellows_measure/process.rs) pauses a running press at the laboratory cut, passes precisely two numbers to a separate listener and sends its single tag to Ebb. The same press receives the decision. No EOF creates an emission. To exercise a press in a shell after the [build](README.md#reproduction) use

```sh
b=target/release/bellows
e=target/release/ebb
"$b" light 1.5 0 0.00000095 | "$b" listen | "$e" standby 1
printf 'copy\n' | "$b" exchange 1.5 0 0.00000095 1
printf 'copy\n' | "$b" exchange 1.5 0 0.00000095 2
```

The second and third commands supply the decision explicitly. The full generator connects all three processes. [standby.csv](standby.csv) retains all ten runs. The shallow trial at $g=1.5$ has already done work and receives `T`. At $g=2$, $\zeta=0.05$ and the deeper recess, it receives `W` without any output. The first decision can therefore fail in either direction.

## Sending the same two rays again

The original preparation places the first ray at the face. A copy uses the same two energies and spacing, starting both fronts an extra $\ell c\tau$ from the **original** reference planes. It costs $2E=0.00048827379953$ with zero total launch momentum. Both coordinates and velocities survive the decision. The external source supplies the new pair. No face is reset to accommodate it.

Here is the undamped shallow trial at $g=1.5$. The numbers count only further output after the decision. [path.csv](path.csv) gives the full sweep. A quiet trial advances without any new light.

| Input after $4\tau$ | Further work through $12\tau$ | Upper bound on additional work after $12\tau$ |
|---|---:|---:|
| Quiet | 7.15681e−9 | 4.73253e−8 |
| Copy, $\ell=1$ | 2.02449e−9 | 0 |
| Copy, $\ell=2$ | 6.14052e−7 | 3.01820e−7 |

With the last ray clear, there is no force to tap centre motion. The remaining internal energy $I$ can only decrease. To put any power into the load requires at least $ka^2/2$ still present at that instant. Thus future work is bounded by $[I-ka^2/2]_+$. The short copy has already lost to quiet even if we wait forever. The long copy has already produced **more than eleven times** the quiet lifetime upper bound after the decision. With the deeper recess, quiet and the short copy give zero and exhaust their reach. The long copy makes the first output.

The copy supplies the same energy in both trials. The spring's motion determines how much can be used. These inequalities assume no further input and no return from the passive exits. The client cannot recover them from its two optical numbers.
