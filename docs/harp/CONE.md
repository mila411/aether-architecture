# Can the first kick reach the strip twice?

[Harp](README.md) · [Protocol](PROTOCOL.md) · [Spatial control](FROZEN.md) · [Cone check](../../research/aether-harp/examples/harp_cone.rs) · [Measurements](cone.csv)

At time 16 the laboratory can replace the recipient and leave both travelling skins untouched. How much of the first delivery is still coming towards the new recipient?

There are two different questions. A disturbance of a skin can be absent from the strip because it has travelled elsewhere. The recipient can also have changed the next disturbance while the first one was passing. This experiment counts arriving paths even when their amplitudes sum to zero. It leaves the receiver coupled during each passage.

## A support calculation

Let $h=1/n$. The two skins each have $16n$ sites. The strip occupies $7n$ through $9n-1$. The laboratory observes two windows of step indices.

$$
A=[11n,15n),\qquad B=[19n,23n).
$$

Nothing switches in the natural dynamics at these cuts. Start the check at section $t_0=11n$ and require zero light in the optical road. The model has no mechanism for launching more. All following changes of a skin are either local interactions with a recipient or transport by one site.

Subtract the back skin's right and left characteristics from the corresponding front ones to obtain $R,L$. At site $k$ the impulse density $j$ gives the front $-j$ and the back $+j$. Each change splits equally between the two characteristics. Thus **both** relative characteristics at $k$ change by $-j$ before moving. With $\ell=t-t_0$ the relative speed before step $t$ is

$$
u_t(k)=R_{t_0}(k-\ell)+L_{t_0}(k+\ell)
-\sum_{s=t_0}^{t-1}\big[j_s(k-(t-s))+j_s(k+(t-s))\big].
$$

Indices wrap modulo $16n$. Extend $j$ by zero outside the strip. This identity follows by translating each kick separately. It holds for the recorded impulses of a nonlinear recipient too. Those impulses depend on the actual trajectory.

For two sites in the strip, a direct arrival requires a delay whose residue modulo $16n$ lies in $[0,2n-1]$ or $[14n+1,16n-1]$. For $s\in A$ and $t\in B$, the delay lies between $4n+1$ and $12n-1$. These sets are disjoint. **No characteristic carrying a kick from A can take that kick directly to a site in B.** This statement holds before adding any amplitudes. It allows a later kick to relay an earlier change.

The [independent check](../../research/aether-harp/examples/harp_cone.rs) leaves the characteristic labels fixed. A kick at $(t,k)$ updates the right label $k-\ell$ and the left label $k+\ell$. Separate sums hold impulses in A, in the gap and from the beginning of B onward. Two integer counts per label preserve the number of nonzero kicks in A and the gap. The check reconstructs the speed before each step throughout the strip, then checks both characteristics on the full ring at times 16, 19, 23 and 24. It never moves an array by a site.

## The replacement test

Run a second preparation with the coupling set to zero. Compare its skin state at $11n$ with that of the coupled preparation. At $16n$ branch the coupled world.

* `keep` lets the original recipient continue.
* `replace` puts identical pairs at rest in their initial positions. For two wells this means the negative minimum. All material parameters are unchanged. The branch accounts for the energy of the removed pairs separately. The laboratory supplies this intervention.

The free continuation of the section at $11n$ supplies incident right and left fields. Test whether interchanging those fields and reflecting strip index $i$ to $2n-1-i$ maps every sample in A to the corresponding one in B, $8n$ steps later. This condition concerns the incident field. The total speed during an interaction includes the receiver's own reactions.

Suppose that the recipient is initially at rest in A, the free inputs match in reflection and there is no exchange in the gap $[15n,19n)$. A fresh recipient starts B in the same state as the original started A. At the first step the local speeds agree in reflection by the support calculation. Equal input and equal state give equal local kicks and equal new recipient states. At every subsequent step the earlier kicks **in that same window** arrive along reflected paths. Induction gives a reflected copy of the entire first interaction. This argument does not require weak coupling or a harmonic spring.

The local update must select a unique solution. For a harmonic spring the velocity equation has a positive linear coefficient. For the two-well potential, the derivative of the divided difference with respect to the new position is at least $-\mu\omega^2/4$. The derivative of the velocity equation is therefore at least $2\mu+(ha)^2-\mu(h\omega)^2/4$ for the gain $a$ fixed at the beginning of the step. The resolution guard $h\omega\le 1/2$ makes this positive. Floating-point root tolerances and equality of bits are separate tests.

The conclusion is conditional. Lowering the yield speed can introduce earlier impulses or intermediate contacts. A biased optical footprint can make the incoming fields asymmetric. Either change can defeat the replacement argument without sending any direct ray from A to B. An absence of work alone would also be too weak a condition. The check looks for both $j$ on the skins and `drive` on the recipient.

## A second identity in darkness

In the harmonic runs, also reverse the displacement, momentum or both at the branch. For $y=0$ the coupling is constant. With no optical drive, the entire skin and recipient update is linear. Write $Z$ for the vector of all recipient positions and momenta at the same later step. Since each branch starts with the same skin fields,

$$
Z_{\rm keep}+Z_{\rm both}=2Z_{\rm replace}
=Z_{\rm reverse\ q}+Z_{\rm reverse\ p}.
$$

This identity concerns signed states. Squaring them first would change the test. A positive yield speed allows the gain to change as the branches separate. In that case the same discrepancies are diagnostics with no imposed zero.

## Read the table

Run `harp_cone NEW_DIRECTORY`. The optional trailing `--sample` selects three small preparations at $n=16$ and gear 1. The full table uses $n=16,32,64,128$, gear 1 or 4, reduced mass density 1 and the [narrow road](PROTOCOL.md). The two branches share a prefix. Each preparation gives two rows.

| Case | Spring | Change from $y=1/8$ and the default footprint |
|---|---|---|
| `eight`, `sixteen` | Harmonic with $\omega=2\pi/8$ or $2\pi/16$ | None |
| `well22`, `well40` | Two wells with $\omega=14/16$ and $d=22/(2000\omega)$ or $40/(2000\omega)$ | None |
| `biased` | Harmonic, period 16 | Paired spatial sampling with energy factors 0.99 and 1.01 |
| `low`, `linear` | Harmonic, period 16 | $y=1/32$ or $0$ |

The periods describe the spring parameter. The midpoint rule sets the discrete free phase. Ticks are zero based. Each row covers the interval $[0,24n)$.

| Columns | Meaning |
|---|---|
| `pre`, `gap`, `post` | Site and tick pairs with nonzero skin impulse or recipient drive before A, between A and B, or after B |
| `first_j`, `second_j` | Number of nonzero skin impulses in A and B |
| `last_near`, `first_return` | Last possible tick on the initial traverse and earliest possible re-entry, over actual nonzero kicks in A. For local site $i$ and $d_i=\max(i,2n-1-i)$ use $s+d_i$ and $s+16n-d_i$. Both columns are $-1$ without a kick |
| `first_hits`, `gap_hits` | Number of paths from nonzero kicks in A or the gap reaching samples in B, counting both directions and every site reached |
| `first_peak` | Largest absolute accumulated contribution from A on any right or left label anywhere on the ring |
| `gap_peak`, `self_peak` | Largest absolute contribution on either label in B from the gap or from earlier steps of B |
| `initial_error`, `free_mirror` | Maximum difference of the two relative characteristics against the disconnected preparation at $11n$, then maximum reflection discrepancy of the coupled section propagated freely |
| `ray_error`, `speed_error` | Maximum reconstruction errors on the full ring at the cuts and on the strip at each step from $11n$ |
| `eligible` | Sufficient input checks for the replacement comparison. Requires a nonempty first skin response and zeros for `pre`, `gap`, `initial_error`, `free_mirror` and `first_hits`. The keep branch still has the old recipient |
| `u_error` through `p_error` | Maximum absolute differences against the reflected first window for incoming speed, skin impulse density, drive density, work density, updated displacement and updated momentum density |
| `unequal` | Number of reflected site and tick pairs with unequal bits in at least one of those six quantities, including the sign of zero |
| `first_work`, `second_work` | Net signed work in A and B, summed over cells including their widths |
| `at16`, `carried`, `at24` | Recipient energy before branching, old energy set aside, and energy still in the active recipient at the cut |
| `both_error`, `split_error` | Maximum absolute discrepancies in the two linear identities for all recipient components after each step following the branch. The two rows share the same values. Two-well rows use $-1$ |
| `energy_error`, `momentum_error`, `work_balance` | Largest global energy, momentum and receiver work discrepancies across the laboratory audits for that branch |

The path exclusion uses integer geometry. The fields, impulses and tests of equality use binary64. The reconstruction and zero-yield linear checks reject absolute errors of $10^{-10}$ or more. No tolerance turns a failed mirror comparison into a successful one.

## Which replacements restored the first contact?

Every path count from A into B is zero in [all 112 rows](cone.csv). The effect of a kick in A can still be found elsewhere in the ring. At $n=64$, gear 1 and period 16, the first possible re-entry into the strip from A is tick 1740. The second window has already closed at 1472. The energy of the old pairs went into the intervention ledger on replacement. No point of either skin was reset.

All 32 eligible replacements reproduce all six columns of the reflected contact bit for bit. All 24 replacements with a biased spot, low yield or zero yield fail that comparison. In the period-16 example, keeping the old motion turns a second payment of about $+2.414\times10^{-6}$ into a return of about $-2.414\times10^{-6}$. Skin history survives elsewhere in both copies. In the eligible examples it cannot be the messenger between these two windows.
