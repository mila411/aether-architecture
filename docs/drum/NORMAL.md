# Can a second reflection remove the first motion?

[Drum](README.md) · [First protocol](PROTOCOL.md) · [Order window](ORDER.md)

This control was designed **after** the co-oriented strip and the comparison with Bellows. The bound and the scaling predictions below precede the separate orientation runs. The motivation is the change of sign between the two experiments. More than one law changed between them.

## Reverse the normal only

Take a free ring, $L=16$, $c=8$. Keep the same turn and the same two disjoint intensity profiles. At each illuminated point prescribe one incidence direction $s=\pm1$. A spot on the far side of the skin now presents the local speed $sv$ to the same contact and delivers a signed impulse $sJ$ to the skin. Elastic waves keep their world directions. This reversal cannot be achieved by changing the sign of the field amplitude.

Split the resting launch block into two equal halves of mass 4. Each pays for its own recoil. For two equal incident energies $E$ the price is $2E+E^2/(4c^2)$ in either orientation. The net incident momentum changes. The sources must carry the difference. Observe the two integrated energies at the original positions.

At separation 2 choose a left-first illumination with delay 2. Only the right-going wave of the first push reaches the second spot. If $R$ is the weak autocorrelation under the original preparation, the first minus second output should begin at $s_1s_2 E^2 R(0)$. Reversing incidence should switch the brighter spot. Also test before, near and after the encounter.

## Both waves at once

Place the second spot at the antipode and wait exactly half a circuit. Both travelling profiles coincide with those made by the new light. With equal orientations their amplitudes should add at first order, leaving $4R(0)E^2+O(E^3)$ in the skin. Opposed illumination should cancel both first-order profiles. That would leave $O(E^2)$ in wave amplitude and **$O(E^4)$ in elastic and kinetic energy**. The later light should carry away the earlier loss to leading order. Test convergence by changing both dose and mesh. Perturb the delay. Retain the linear turn as a control.

Exact cancellation of all motion has a separate obstruction. Let the left light arrive first in direction $+1$, the right second in direction $-1$. Write $W_1=E-E_{1,\mathrm{out}}$ and $K$ for final skin energy. Conservation gives

$$
E_{2,\mathrm{out}}=E+W_1-K,\qquad
P_{\mathrm{skin}}=(K-2W_1)/c,\qquad
K\geq \frac{P_{\mathrm{skin}}^2}{2L}.
$$

The last inequality follows from the kinetic energy of a skin of total mass $L$. If $W_1>0$, setting $K=0$ would demand a moving skin of zero energy. With the weak prediction, $K/E^4$ should have a positive lower limit of at least $2R(0)^2/(Lc^2)$.

Compute $K$ directly from both travelling profiles. Keep a separate account of the energy and signed momentum still inside the turn at every active step. Use a second solver and compare its same-side answers with the original implementation. Do not infer the small residual by subtracting two large optical totals.

For this aligned antipodal case the support gives a tighter check. Each travelling profile occupies at most $D=1/2+1/2+1/4=1.25$ in material length. The pressure projections from the two spots coincide in each direction. Cauchy–Schwarz applied to the two profiles gives $P^2\le 2D K$. Test this bound as well as the whole-ring bound. Off alignment, measure the actual supports separately.
