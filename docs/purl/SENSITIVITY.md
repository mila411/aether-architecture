# How close must a neighbour be?

[The twelve designs](RESERVED.md) · [Resolution check](narrow.csv)

At 64 steps per unit only 1118 passed the lifetime test among the undisturbed pairs. The one win in the disturbances belonged to 514 with extra seed 49214. At 256 steps an earlier one-unit record appears. We will retain this error rather than let the later observer count as the second.

We have also seen that 1118 has a very small confinement reserve at the start of the desired window. We now know to look for **smaller** perturbations. Take 32 new disturbances with seeds 65536 through 65567 at 2⁻²⁴. Divide all six components by the same number, chosen from 1, 4, 16, 64, 256, 1024 and 4096, before adding the disturbance. Use the same turn and spatial rotation as before. This narrows the spread around one selected warm point. It does not cool an entire line.

Keep both 128 and 512 steps per unit and inspect every eighth seed at 2048 as well. Use the same three criteria and all failures. For each divisor count both resolutions agreeing on a whole-life result. This is a sensitivity study around an exceptional case. It cannot establish a guaranteed neighbourhood, an operating temperature or a universal decoder.
