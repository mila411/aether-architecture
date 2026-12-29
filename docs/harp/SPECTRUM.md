# How much can the second press take back?

[Harp](README.md) · [Protocol](PROTOCOL.md) · [Cone check](CONE.md) · [Projection code](../../research/aether-harp/examples/harp_spectrum.rs) · [Frequency scan](spectrum.csv) · [Mesh and coupling](weak.csv)

When the work turns negative, the skins recover energy from the receiver. To recover all of it they must cancel the motion at every site. We can test the difference without integrating another oscillator.

Use the narrow preparation in the protocol, reduced mass density $\mu=1$, yield speed $y=1/8$ and no collection at the lamp. There is one initial optical sheet. The laboratory sums over steps $[0,16n)$ and $[16n,24n)$. Neither cut initiates a contact. All impulses within either window count, including any extra contact.

Two calculations share the same geometry and projection.

* **Prediction**. Run the road with gear $g=0$. The skin velocities give the leading response per unit gear, before measuring the coupled trial. This input differs from the [earlier frozen control](FROZEN.md), which replays whole-cell impulses obtained from Coil.
* **Reconstruction**. Measure the actual impulses on the recipient during a coupled run. Project them directly and check the resulting signed state at both cuts against the stepped pairs. This check shares the measured forcing with the run. It cannot predict that forcing by itself.

## The impulse that turns the spring

Let $h=1/n$. The drive density is $d=ha(u-j)$ with gain $a$ and skin impulse density $j$ from the [contact law](PROTOCOL.md). The work in one cell is $h j(u-j)$. Those three quantities have different roles.

For a harmonic pair, set $z=p+i\mu\omega q$, $\lambda=h\omega/2$ and $\theta=2\arctan\lambda$. Substituting the midpoint equations gives

$$
(1-i\lambda)z'=(1+i\lambda)z+d,\qquad
z'=e^{i\theta}z+\cos(\theta/2)e^{i\theta/2}d .
$$

Every array below has one complex number per site. Its energy norm and real inner product are

$$
\langle X,Y\rangle=\frac{h}{2\mu}\sum_i\operatorname{Re}(\overline X_iY_i),
\qquad \|X\|^2=\langle X,X\rangle .
$$

For a sequence $f_t$ and a cut at step $b$, sum the rotations explicitly,

$$
L_{a,b}(f)=\cos(\theta/2)\sum_{t=a}^{b-1}
   e^{i(b-t-1/2)\theta}f_t .
$$

Write $X=L_{0,16n}(f)$, $Q=L_{16n,24n}(f)$, $\phi=8n\theta$ and $P=e^{i\phi}X$. Starting at rest and using $f=d$, the two states are $X$ and $P+Q$. In the coupled world $Q$ already includes the effect of the first motion on the second interaction. Replacing that motion with quiet pairs is a different trial.

At $m=0$ the masses are free. The calculation observes $p$ and its kinetic energy. The factor $\omega$ has removed all sensitivity to $q$. Zero energy there cannot certify a return to the initial separation.

## The sign and the remainder

Let $S=\|X\|^2$, $\eta=\|Q\|/\|X\|$ and $c=\langle P,Q\rangle/(\|P\|\|Q\|)$. The example requires both projected contributions to be nonzero. For the actual drive,

$$
W_1=S,\qquad
\frac{W_2}{S}=\eta^2+2\eta c,\qquad
r=\frac{\|P+Q\|^2}{S}=1+\frac{W_2}{S}.
$$

The second window returns energy exactly when $c<-\eta/2$. For $\eta\geq2$ even perfect opposition cannot give a refund. Erasure requires $Q_i=-P_i$ at **every** site. A cancellation in a sum across sites would be insufficient.

With $A_i=|P_i|$ and $B_i=|Q_i|$, expand the ratio into three nonnegative terms,

$$
r=\underbrace{(1-\eta)^2}_{\text{size}}
 +\underbrace{\frac{h\sum_i(\eta A_i-B_i)^2}{2\mu\eta S}}_{\text{shape}}
 +\underbrace{\frac{h}{2\mu S}\sum_{A_i B_i>0}
 \frac{|B_iP_i+A_iQ_i|^2}{A_iB_i}}_{\text{phase}} .
$$

The first two terms measure total strength and the distribution of magnitudes along the strip. In the third, a site contributes in proportion to $2A_iB_i(1+\cos\Delta_i)$ for relative angle $\Delta_i$. The squared form avoids subtracting nearly equal energies. A site occupied in only one window has no angle to compare. Its mismatch is already counted in the first two terms.

A separate expansion asks whether the second window simply mirrors the first. Reflect site $i$ to $2n-1-i$ with $R$. Write $X_\pm=(X\pm RX)/2$ and $e=Q-RX$. Orthogonality of the even and odd parts gives

$$
r=\frac{4\cos^2(\phi/2)\|X_+\|^2
        +4\sin^2(\phi/2)\|X_-\|^2
        +\|e\|^2+2\langle P+RX,e\rangle}{S}.
$$

At $\phi=\pi$ and $e=0$ the remainder is four times the initial odd energy fraction. With a moving recipient the last two terms matter. The cross term can have either sign. The [support calculation](CONE.md) explains how the recipient can change the second press even when kicks from the first cannot reach the strip directly during that press.

## What the disconnected road predicts

Record the pre-contact speed $u^0$ of the front skin relative to the back with gear zero. The two optical patches are disjoint from the strip, so reading before the step gives the incident speed. Let $T_y(u)=\operatorname{sgn}(u)(|u|-y)_+$ and $\alpha(u)=T_y(u)/u$ with $\alpha(0)=0$. The disconnected calculation projects $f^0=hT_y(u^0)$ into $(X^0,Q^0)$. Its actual drive vanishes.

In the coupled run the discrepancy splits exactly as

$$
\frac{d_g}{g}-f^0=
  h[T_y(u_g)-T_y(u^0)]-h\alpha(u_g)j_g .
$$

Project both terms separately into pairs of windows $U,V$, respectively. With $F^0=(X^0,Q^0)$ and $F_g=(X_g,Q_g)$ use the sum of the two squared norms on this product space. Then

$$
\mathrm{change}^2=\frac{\|F_g/g-F^0\|^2}{\|F^0\|^2}
=\frac{\|U\|^2+\|V\|^2+2\langle U,V\rangle}{\|F^0\|^2}.
$$

The first term includes all earlier changes in the incident speeds, including those within the same window. The second is recoil during the current step. A large first term alone cannot identify a direct path between windows.

For fixed mesh and a finite horizon, the initially quiet pair has velocity $O(g)$ for bounded incident speeds. Thus $j_g=O(g^2)$. With a common incoming field followed by linear skin transport, the accumulated change of incoming speeds is $O(g^2)$ as well. The clipping function is Lipschitz even at the threshold. Under these conditions `change` is $O(g^2)$, and the leading energies scale as $g^2$. This estimate need not be uniform in the mesh. In particular it gives no relative error bound for a vanishing final energy.

## Two sweeps

Run `harp_spectrum NEW_DIRECTORY`. Add `--sample` for six checks at $n=64$. Each full run writes two tables with identical columns.

* `spectrum.csv` has 513 rows with $n=64$, $g=1$. Aim for $\phi=2\pi m/256$ with $m=0,\ldots,512$. Each point is a fresh coupled run.
* `weak.csv` has 144 rows. At $n=16,24,32,48,64,96,128,192,256$ use periods $T=8,16$ and gears $4,1,1/8,1/32$. For `physical` set $\omega=2\pi/T$. For `tuned` aim for $\phi=16\pi/T$. The scan and the tuned mesh cases use $\omega=2n\tan(\phi/(16n))$. The program computes the realized angle from this frequency and leaves floating-point trigonometric residues in place.

At fixed physical frequency,

$$
8n\theta=8\omega-\frac{2\omega^3}{3n^2}+O(n^{-4}).
$$

At $T=16$ the even multiplier for a perfect mirror is therefore $O(n^{-4})$. Tuning isolates that phase slip. It also changes the spring frequency slightly during the press. Mesh changes still affect the incident field, the threshold samples and the reaction. Compare gears at the same mesh and frequency before comparing meshes. A search through sampled frequencies leaves open what happens between them.

## Reading the columns

| Fields | Meaning |
|---|---|
| `n,mode,m,period,gear,omega,theta,phi` | Preparation and realized angles in radians. The scan leaves `period` empty and the mesh table leaves `m` empty |
| `at16,at24,first_work,second_work,ratio` | Stored pair energies, signed payments summed directly from local work and their endpoint energy ratio `at24/at16` |
| `motion_error` | Largest absolute mismatch in $p$ or $\mu\omega q$ between the two projected states and the stepped pairs |
| `work_error,unresolved` | Maximum absolute disagreement of the two energy changes with work or of the two energies with their projections, then total absolute work flagged as unresolved by the contact solver |
| `change,prior2,local2,feedback_cross,split_error` | Relative amplitude change, three terms of its square and the largest absolute component error in the projected split |

The remaining columns occur twice. `bare_` uses $f^0$ and gives energy coefficients per $g^2$. `drive_` uses $d_g$ and gives actual energies.

| Suffix | Meaning |
|---|---|
| `one,two,work,ratio` | First and final energies, signed difference and final to first ratio |
| `eta,corr` | Relative strength and real normalized inner product |
| `size,shape,phase` | The three nonnegative contributions to the ratio |
| `momentum,spring` | Final kinetic and elastic energies divided by the first energy |
| `odd` | Odd fraction of the first energy |
| `even_left,odd_left,defect,cross` | The four terms in the reflected expansion, including the signed cross term |
| `closure` | Maximum absolute ratio discrepancy using the correlation, the three nonnegative terms, the kinetic and elastic energies or the reflected expansion |

The implementation uses binary64. It checks the drive split at every site to $10^{-13}$ and its normalized squared norm to $10^{-11}$. It rejects a component error of $10^{-11}$ in the motion or $10^{-12}$ in the projected split, an energy discrepancy of $10^{-9}$ times the first energy, a ratio discrepancy of $10^{-9}$ against the stepped pairs, or an algebraic closure error of $10^{-11}$. These checks test agreement of computations. They do not set an erasure threshold.

## A half turn at 64 cells per unit

In the small check at $m=128$, $g=1$, the first press leaves $2.4139560\times10^{-6}$ in the pairs. The second returns $2.4135455\times10^{-6}$. The remaining fraction is $1.7006492\times10^{-4}$. The strength term contributes $1.96520\times10^{-5}$, the spatial distribution $1.49762\times10^{-4}$ and the local phase mismatch $6.51030\times10^{-7}$. Most of the residue here comes from **where** the two presses were strong.

The disconnected calculation predicts a reflected second drive in this example and a remaining fraction of $1.4921151\times10^{-4}$. With gear reduced from $1/8$ to $1/32$, `change` drops from $3.6090\times10^{-5}$ to $2.2557\times10^{-6}$. The second press approaches the reflected prediction as the back reaction weakens. The reflected prediction itself still leaves energy.

## How far did the prediction hold?

The sign of the net work agreed between the disconnected prediction and the coupled recipient at all 513 sampled frequencies. The second window takes energy back at $m=86$ through $170$ and $342$ through $426$, inclusive. The other 343 samples store more. Agreement of signs at these points says nothing about the exact locations of the zeros between them.

The smallest measured ratio in that sweep is at $m=128$. At this point the size, spatial shape and angle terms account for about 11.56%, 88.06% and 0.38% of what remains. The nominal period-16 run has a slightly **smaller** residual than this tuned grid point. A minimum among the samples need not be the best spring.

At $n=64$ in the tuned half turn, `change` divided by $g^2$ is 0.0023044, 0.0023098 and 0.0023099 for $g=1,1/8,1/32$. The computed $E_2/E_1$ tends towards the result predicted by the disconnected strip. Holding $g=1$ and the period at 16 instead, the ratios for $n=48,64,128,256$ are 0.00016257, 0.00017006, 0.00017967 and 0.00018181. These measurements do not demonstrate that refinement erases the residual.

Across the [scan](spectrum.csv) and the [mesh and coupling trials](weak.csv) the largest motion discrepancy was below $6.0\times10^{-15}$. The largest work discrepancy was below $3.4\times10^{-17}$. No unresolved work was recorded.
