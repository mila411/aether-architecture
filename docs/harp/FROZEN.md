# Two strokes on a frozen road

[Harp](README.md) · [Coil's double stroke](../coil/DARK.md) · [Impulse table](../coil/pixels.csv) · [Rust](../../research/aether-harp/examples/harp_frozen.rs) · [Frequency sweep](frozen.csv)

At half a turn, the second stroke brings a single oscillator exactly to rest. Spread the same mass over the 128 sites of the strip and some motion must survive. The difference can be traced to four samples near one edge of the impression.

## What is frozen?

Use the 226 occupied cells of Coil's two impressions. Each row supplies the impulse delivered over a whole cell during one tick. The old work column plays no part. At $n=64$ the step and cell width are $h=1/64$. Write $J_{ti}$ for the impulse at site $i$ and tick $784+t$, with missing entries equal to zero. Each impression spans $L=15$ ticks. The second starts $D=512$ ticks later, including the duration of the first. The program checks the entire reflected input,

$$
J_{D+t,i}=J_{t,127-i},\qquad 0\le t<L .
$$

The **local** receiver has one independent oscillator per site. With reduced mass density $\mu=1$, each has mass $M=\mu h$. The **pooled** receiver sums the impulses across sites on every tick and drives one oscillator of mass $128\mu h=2$. Both start at rest with zero extension. All impulses are external here. The recorded strip cannot respond to either receiver. This control tests the effect of spatial resolution on a linear response. It cannot establish that the coupled medium would supply these forces or pay the same bill.

## Which frequency?

Let $P$ denote the momentum of a whole oscillator and $q$ its extension. At one site $P=hp$ in terms of the momentum density in the [protocol](PROTOCOL.md). For one step write a bar for the midpoint and a prime for the next state. A spring with stiffness $M\omega^2$ gives

$$
q'=q+h\bar P/M,\qquad P'=P+J-hM\omega^2\bar q,\qquad
\Delta E=J\bar P/M,\qquad E=\frac{P^2}{2M}+\frac{M\omega^2q^2}{2}.
$$

The direct calculation advances these real variables through both impressions and all intervening ticks. It checks the total work of the imposed impulses against the final energy. For the independent calculation set $z=P+iM\omega q$, $\lambda=h\omega/2$ and $\theta=2\arctan\lambda$. Then

$$
z'=e^{i\theta}z+\frac{J}{1-i\lambda}, \qquad E=|z|^2/(2M).
$$

The phase between matching ticks is $\phi=D\theta$. The midpoint rule makes $\theta$ differ from $h\omega$. At zero frequency energy measures momentum only. A free displacement costs nothing in that limit.

For the first impression alone compute its final amplitude at section 799,

$$
A_i=\cos(\theta/2)\sum_{t=0}^{L-1}J_{ti}
           e^{i(L-t-1/2)\theta}.
$$

With $R$ the reflection $i\mapsto127-i$, the final local vector at section 1311 is $e^{i\phi}A+RA$. Its even and odd parts come from $A_\pm=(A\pm RA)/2$. These parts are orthogonal. Reflecting the whole vector gives the ordering of the two terms in the protocol and preserves its norm. Put $E_\pm=\|A_\pm\|^2/(2\mu h)$. The two local energies are

$$
E_1=E_++E_-,\qquad
E_2=4\cos^2(\phi/2)E_+ + 4\sin^2(\phi/2)E_-.
$$

Pooling removes the odd part before the response. The first pooled energy is $|\sum_i A_i|^2/(2\cdot128\mu h)$ and the pooled ratio is $4\cos^2(\phi/2)$. Both ratios compare the energy after both impressions with that after the first. A ratio below one means the imposed second force took energy back.

## What cannot disappear?

Throughout $0\le\theta\le\pi/16$, the first pooled amplitude is nonzero. All impulses are positive and their phases fit in an arc of width $14\theta<\pi$. Their projections on the middle of that arc have the same sign. The even part must therefore survive the first impression.

Sites 58 and 69 are reflections of each other. At ticks 785 through 788 the impulse at 69 strictly exceeds that at 58. At every other tick in the first impression the two are equal. The four positive differences occupy an arc of width $3\theta<\pi$. Thus $A_{69}-A_{58}\ne0$ and $E_->0$ throughout the same continuous interval. The two gains in $E_2$ cannot vanish together. **No frequency in this interval erases the entire local response.** At a half turn $E_2=4E_-$, even though the pooled response vanishes.

The first half turn occurs at $m=128$, with $\omega\simeq0.392700314$.

| Receiver | First energy | Energy after both | Ratio |
|---|---:|---:|---:|
| Pooled | $8.92141344\times10^{-6}$ | $0$ | $0$ |
| Local | $1.35379346\times10^{-4}$ | $5.54959792\times10^{-8}$ | $0.000409929436$ |

The pooled zero follows from the phase index. The direct binary64 ratio was about $3.7\times10^{-31}$ in the sample check. The program retains the direct value, including its rounding residue. The local residue comes from the measured spatial difference.

## Reproduce the controls

Run from the repository root. The commands put the executable and results in a fresh temporary directory. An optional path to the input table can follow either invocation.

~~~sh
out=$(mktemp -d)
rustc --edition 2021 -O research/aether-harp/examples/harp_frozen.rs -o "$out/frozen"
"$out/frozen" > "$out/frozen.csv"
"$out/frozen" --dense > "$out/dense.csv"
~~~

The default sweep uses $\theta=2\pi m/131072$ for $m=0,\ldots,4096$. The column `phase` is the unwrapped $D\theta$ in radians. Columns ending in `first` or `second` give energies. Both `direct` columns give ratios obtained from the actual 527 ticks. The last column gives the larger absolute discrepancy between the two direct ratios and their frequency predictions. Tests compare first energies separately, so an error in the normalization cannot hide in a ratio.

For `--dense` use $\theta=\pi j/(16\cdot1048576)$. At each mirror pair take the sum or difference $s^\pm_{ti}=J_{ti}\pm J_{t,127-i}$ for $i<64$. First compute

$$
c_d^\pm=\sum_{i<64}\sum_{t=0}^{L-1-d}s^\pm_{ti}s^\pm_{t+d,i},\qquad
P_\pm(\theta)=c_0^\pm+2\sum_{d=1}^{L-1}c_d^\pm\cos(d\theta).
$$

These two polynomials replace $E_\pm$ in the local ratio because the common factor cancels. The code evaluates the cosines by recurrence. Each row covers one band $b=0,\ldots,15$ with $65536b\le j<65536(b+1)$. It reports the first minimizing grid index, its local ratio, then the local and pooled ratios at $j=65536b+32768$. The final endpoint $j=1048576$ appears as $m=4096$ in the default sweep. A grid minimum makes no claim about the exact position of a continuous minimum.
