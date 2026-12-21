# Shoal · A local law with no surviving aperture

[Experiment](../notes/ETHER_SHOAL.md) · [Optical contact](../../research/aether-shoal/src/lib.rs) · [Motion](../../research/aether-shoal/src/sheet.rs) · [A second evaluation of the motion](../../research/aether-shoal/tests/spreading.rs)

## What came from the sources

In [chapter I of the *Treatise on Light*](https://www.gutenberg.org/files/14725/14725-h/14725-h.htm), Huygens builds a wavefront from the concurrence of small disturbances and considers waves crossing without destroying each other. [Maxwell, article 792](https://en.wikisource.org/wiki/A_Treatise_on_Electricity_and_Magnetism/Part_IV/Chapter_XX), relates wave energy to pressure. [Smith's digital waveguides](https://dsprelated.com/freebooks/pasp/Digital_Waveguides.html) give a computational way to represent motion as two travelling components. These are separate sources of ideas. The historical texts supply no aperture equation for this experiment.

Here the optical field crosses a sheet and the induced motion travels *along* it. Light has two external faces. We invent a material yield, a pressure exchange and a dissipative transport rule. The equations do not model three-dimensional electromagnetism or derive a historical theory of the ether. It is a new discrete medium in the project. In particular, it retains neither the moving sections nor the optical delay lines of [Vane](../vane/README.md).

## State before a contact

Each sample stores exactly two real travelling amplitudes $r,l$. In our units the local velocity, strain coordinate and mechanical energy are

$$
v=r+l,\qquad s=r-l,\qquad M=v^2+s^2=2(r^2+l^2).
$$

An opening means a connected set of samples where the transmitted fraction $T$ of incident power is positive. Define the amplitude meeting the material by

$$
a(v) = \sqrt{1-\epsilon}
\begin{cases}
1 & |v|\le Y,\\
Y/|v| & |v|>Y,
\end{cases}
\qquad T=1-a^2 .
$$

Normally $Y=1/2$ and $\epsilon=0$. The same law holds everywhere. In particular $v=0$ is well-defined. A sample with $r=-l$ can have large energy and still be closed. With any resolved positive leakage $\epsilon$ there is no exact global blackout. A finite detector floor can hide leakage but cannot restore that property of the material.

Locations, component counts and all opening histories belong to the [bench](../../research/aether-shoal/src/bench.rs). The material uses no stored open flag, threshold crossing, phase of an experiment, last owner or reserved destination. It still has sites, neighbour relations, equal time steps, two mechanical directions and two optical faces. The *capacity* to open is prescribed at every site. The places, times and connected regions where that capacity is exercised are outcomes.

## Pressure and payment

For one incident optical vector $X$ (two polarizations with two real quadratures each), put $U=aX$, $E=\|U\|^2$ and choose $\lambda=+1/8$ on the front face or $-1/8$ on the back. This sign comes from the incident face. Changing the sign or phase of the optical carrier alone leaves the energy unchanged. Define

$$
c=\frac{1-\lambda^2 E}{1+\lambda^2 E},\qquad
k=\frac{2\lambda}{1+\lambda^2 E}.
$$

The emerging fields and the new mechanical velocity are

$$
X_{\rm through}=\sqrt T X,\qquad
X_{\rm back}=(c-kv)U,\qquad v'=cv+kE .
$$

The two travelling components each receive $(v'-v)/2=kE(1-\lambda v)/2$. This keeps $s$ fixed. Since $c^2+k^2 E=1$,

$$
(v')^2 + E(c-kv)^2 = v^2 + E.
$$

Adding the strain energy and the bypass field closes the local ledger. An approaching sheet can pay energy back into a reflection. A zero transmitted fraction does not prevent an incident beam from exerting pressure. Both outgoing fields leave immediately. No optical energy can arrive later except through another supplied front.

## A step across the medium

Stream $r$ right and $l$ left by one sample. With drift disabled, leave them in place. Then average each component at the destination with weights $d,1-2d,d$ on its three neighbouring values including itself. We use $d=1/8$. This order allows support to move at most two sites in one contact. On the ring the indices wrap. At an absorbing edge there is zero motion outside.

For three incoming samples $X_i=(r_i,l_i)$ with weights $w_i$, the heat at one destination is

$$
Q=\sum_{i<j}w_i w_j M(X_i-X_j).
$$

This weighted variance is nonnegative. Its sum accounts for energy lost under averaging. At an open edge we also charge the outgoing characteristic lost in streaming, and the fraction $d$ of each streamed end sample lost to averaging outside. Heat is a sink in this construction. It cannot change the yield or make a later photon. For a trial initially at rest,

$$
E_{\rm in}=E_{\rm through}+E_{\rm reflected}+\sum Q+E_{\rm escaped}
+E_{\rm removed}+\sum M_{\rm final}.
$$

A cutoff or removal charges the motion actually discarded. An actuator takes its share from the through term once. The effective number of occupied samples in the [pulse record](pulse.csv) is $(\sum M)^2/\sum M^2$, defined as zero at rest. It measures energy concentration, independently of the number of transmitting sites.

## Why reopening can happen

From the state at contact 9 a dark ring evolves by translating each travelling field and convolving it with the repeated averaging kernel. For $j$ more updates the kernel at offset $m$ is the coefficient of $z^m$ in

$$
\left(dz^{-1}+1-2d+dz\right)^j.
$$

The [independent path sum](../../research/aether-shoal/tests/spreading.rs) enumerates positive, negative and stationary averaging steps. From one saved state it reconstructs both signed amplitudes and the open sites through contact 72. No scheduled path reversal enters the stepper.

The two motions can have different signs. At a meeting,

$$
T>0\ \Longleftrightarrow\ r^2+l^2+2rl>Y^2\qquad(\epsilon=0).
$$

The energy lacks the cross term that decides transmission. At the antipode on contact 29 each field contributes about 0.26638. At contact 36 across the whole ring the largest $|v|$ is only 0.01897, while 5.1395 units of motion remain. The [site records](atlas.csv) and [component interventions](cuts.csv) test both claims.

If only diffusion operates, the next $v$ is a convex average of neighbouring velocities. Complete closure in the dark then persists. With drift, the two separate maxima are still non-increasing. Once

$$
\max_i |r_i| + \max_i |l_i| \le Y ,
$$

no future site can open without new incident light. This is sufficient. It need not identify the last opening. The reference ring opens for the last time at 63 and meets the bound at 69. [The lifetime table](bound.csv) retains zero-spreading runs where the test never fires.

## What long averaging cannot remove

On a ring with $0<d<1/2$, the factor $1-2d+2d\cos(2\pi j/N)$ has absolute value below one for each nonconstant spatial mode. Streaming changes its phase. The two means survive. At $d=1/2$ an even ring can also keep the alternating mode. An absorbing line can lose its means at the ends.

Consider FB at the ordinary seven-site patch $P$. The velocity increments from the first and second flashes are $16/17$ and $-(16/17)(1+v_i(8)/8)$ respectively, since both meet closed sites. Their constant parts cancel. The mean velocity after writing is

$$
\bar v = -\frac{16}{17}\frac{1}{8N}\sum_{i\in P}v_i(8).
$$

For $N=64$ this predicts $-0.00031182128665$. Reversing the order reverses the mean. The [long wait](residue.csv) at 32,768 gives a difference of 0.00506947 between two subsequent opposite preparations. Replacing the whole field with its uniform part reproduces that contrast to within $2\times 10^{-14}$ in the recorded run. Subtracting the uniform part instead gives zero contrast at the recorded precision. The finite mean is a consequence of a velocity-dependent second kick and a boundary that retains it. The aperture itself has been gone for more than thirty thousand steps.
