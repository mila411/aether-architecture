# Which part of the first stroke changes the second?

[Harp](README.md) · [Protocol](PROTOCOL.md) · [Mirror control](CONE.md) · [Experiment](../../research/aether-harp/examples/harp_phase.rs) · [Measurements](phase.csv)

A spring can hold exactly the same energy while moving towards the next stroke or away from it. Turn over only its displacement. Turn over only its momentum. Repeat the comparison two time units later, when the same spring has traded some of one for the other.

## Six copies of one section

Use the narrow road, one dose of $1/4$, zero tap, reduced mass density $\mu=1$, yield speed $1/8$ and gain parameter $g=1$ or $4$. Set $\omega=2\pi/T$ for $T=8$ or $16$. A step lasts $h=1/n$ with $n=16,32,64,128$. Sections are states between steps. A cut at time $b$ acts after $bn$ steps and before the next one.

From the original trajectory make six copies at each of $b=14,16,18$. No copy inherits an earlier intervention. The laboratory checks every pair and every travelling skin component at the cut.

| Branch | Change to every pair |
|---|---|
| `Untouched` | Keep $(q,p)$ |
| `ReverseQ` | Set $(-q,p)$ |
| `ReverseP` | Set $(q,-p)$ |
| `ReverseBoth` | Set $(-q,-p)$ |
| `Replace` | Install a resting pair with the same spring. Book all energy of the old pair separately |
| `Disconnect` | Keep the motion and spring, then set the coupling to zero |

The sign changes preserve both potential and kinetic energy. These are interventions by the laboratory. The calculation assigns no cost to building or operating the apparatus that would impose them. Reversing both signs rotates the pair by half a turn. The skins keep moving forward throughout.

Require zero gain at every site outside $[11,14)$ and $[19,23)$ through time 24. Check that the optical road is empty at time 11. An undriven pair can still move, and both skins can still carry the effects of earlier illumination. Nothing is injected at the start of either window.

## A prediction from the first stroke

Use coordinates $(Q,P)=(\omega q,p)$ **after** the intervention. For fields on the strip use $\langle X,Y\rangle=h\sum_i X_i\cdot Y_i$ and $E(X)=\langle X,X\rangle/2$. A free midpoint step rotates by $\theta=2\arctan(h\omega/2)$. With $(c,s)=(\cos\phi,\sin\phi)$ and $\phi=(23-b)n\theta$, the freely continued field at time 23 would be

$$
F_i=(cQ_i+sP_i,\ cP_i-sQ_i).
$$

Take the original pair field at time 15, eight units before the end of the second window. Read it in reverse spatial order to get $M_i=(U_i,V_i)$ from site $2n-1-i$. Neither component changes sign under this reflection. The [mirror experiment](CONE.md) tests when this field is the response of a fresh recipient. For `Disconnect` the reference response is zero. Even for the cut at 14, the time-15 reference comes from an untouched copy. Its last unit of evolution is free.

If the second stroke added the fresh response to the inherited motion, its net payment would be $E(F+M)-E(F)$. Resolve the overlap by the coordinate that carried it at the cut.

$$
\widehat W_2=E(M)+I_q+I_p,\qquad
I_q=h\sum_i Q_i(cU_i-sV_i),\qquad
I_p=h\sum_i P_i(sU_i+cV_i).
$$

Changing the sign of $q$ alone reverses $I_q$ and leaves $I_p$ alone. Compare the actual difference $W_2(\mathrm{ReverseQ})-W_2(\mathrm{Untouched})$ with $-2I_q$ from the untouched row. Repeat with $p$. A further test sums the four measured payments with alternating signs.

$$
W_2(\mathrm{ReverseBoth})-W_2(\mathrm{ReverseQ})
-W_2(\mathrm{ReverseP})+W_2(\mathrm{Untouched}).
$$

The additive prediction gives zero for this contrast. The actual contact depends on the changing speed of the skins. A single sign reversal applied earlier or later acts on different quadratures of the same motion. A half turn commutes with free rotation, so the three `ReverseBoth` cuts supply a timing control. Use the numerical angle $\theta$ even when a delay looks like a quarter period.

Let $Z$ be the measured field at 23 and $D=Z-F-M$. Then

$$
W_2-\widehat W_2=\langle F+M,D\rangle+E(D)
$$

up to numerical error. Measure $W_2$ independently by summing $h j(u-j)$ over the second window. The right side uses the measured end state. It accounts for the discrepancy after the run. Only $\widehat W_2$ is a prediction. A small signed discrepancy can conceal a changed field.

## What reached the skins?

At time 24 collect both directions on both skins over the entire ring into $S$. Subtract the disconnected copy to isolate the change made after the cut. Put $A=S-S_{\rm disconnect}$ and $B=S_{\rm replace}-S_{\rm disconnect}$. With the same width-weighted inner product over these components, measure

$$
\alpha=\frac{\langle A,B\rangle}{\langle B,B\rangle},\qquad
\Vert A-\alpha B\Vert ^2.
$$

A negative projection means that the component along the fresh reaction points the other way. The residue measures how much of the field that comparison misses. The physical change of skin energy includes interference with waves already present. In particular, $\Vert A\Vert ^2$ is nonnegative even when the skins paid the recipient. These comparisons require several copies and access to the complete ring.

## Read the table

Run `harp_phase NEW_DIRECTORY` for 288 rows. The optional trailing `--sample` keeps $n=64$, $g=1$ and the cut at 16 for both periods. Each group of six rows shares the same prefix. `gear` names the original coupling even on the disconnected row.

| Columns | Meaning |
|---|---|
| `first_work` | Signed payment up to the cut, all from the first window |
| `cut_potential`, `cut_kinetic`, `carried` | Active spring energy and kinetic energy just after the cut, then energy removed by replacement |
| `at19`, `at23`, `at24` | Energy of the active recipient at the indicated sections |
| `deposit`, `refund`, `second_work` | Sums of positive transfers and magnitudes of negative transfers over sites and steps in $[19,23)$, then their difference |
| `skin_change` | Combined skin energy at 23 minus its value at 19 |
| `mirror_energy`, `q_term`, `p_term`, `prediction` | $E(M)$, $I_q$, $I_p$ and their sum |
| `state_defect`, `correction` | $E(D)$ and the signed correction $\langle F+M,D\rangle+E(D)$ |
| `free_error` | Maximum component discrepancy of free rotation from the cut to 19 in scaled coordinates |
| `identity_error`, `receiver_error`, `skin_error` | Absolute differences of measured $W_2$ from corrected prediction, recipient energy gain and skin energy loss |
| `skin_signal`, `skin_projection`, `skin_residue`, `skin_vs_keep` | $\Vert A\Vert ^2$, $\alpha$, $\Vert A-\alpha B\Vert ^2$ and $\Vert S-S_{\rm untouched}\Vert ^2$ |
| `energy_error`, `momentum_error`, `work_balance` | Largest discrepancies at audited sections in global energy, momentum components and cumulative recipient work. The energy and work audits include `carried` |
| `unresolved` | Sum of absolute transfers through time 24 whose local state or energy failed to change at machine precision |

The run rejects a free rotation discrepancy of $10^{-11}$ or more and any of the three second-window balance discrepancies of $10^{-13}$ or more. It requires exactly zero deposit and refund after disconnection. These tolerances test arithmetic. The sign of a small payment must still be assessed across meshes.

## The sign resides in a pair of coordinates

Here is the net transfer in the second window in millionths of the energy unit, with $n=64$, $g=1$ and a cut at 16. The period is the continuum parameter. See [all cuts and meshes](phase.csv).

| Period | Unchanged | Reverse extension | Reverse momentum | Reverse both | Replace | Disconnect |
|---|---:|---:|---:|---:|---:|---:|
| 8 | +7.19086 | +6.42325 | −1.63032 | −2.41079 | +2.41121 | 0 |
| 16 | −2.41355 | +7.00296 | −2.21398 | +7.19901 | +2.41396 | 0 |

Only 8.06% of the period-eight recipient's energy is potential at this cut. Reversing the momentum turns a payment into a refund. For period sixteen, about 97.94% is potential. Reversing the deformation turns a refund into a payment. Both sign reversals leave every energy at the cut unchanged. A later cut generally puts the old motion in a different coordinate. These interventions depend on the laboratory. The natural step has no reset operation.

The skins give another view of the same changes. For period sixteen the projection of the perturbation with respect to the detached field on the fresh recipient's signal is −0.75857 for the original and +2.67135 with extension reversed. The historical difference leaves the strip again. Across all 288 rows the largest discrepancy between the signed payment and the change in the skins was below $2.9\times10^{-18}$.
