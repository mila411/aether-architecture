# Which preparations can never touch?

[Murmur](README.md) · [Integer calculation](../../tools/murmur/forever.rs) · [Change the nine signs](index.html#phase) · [Finite trials](phases.csv)

A missed contact by 128 is ordinarily an observation about 128. For a particular family we can do better. Fix the [standard chamber](MODEL.md), 32 steps per unit, B half first, a cut at 32, and cold output masses at 1.5. Work here means a first compression at a completed local turn. The calculation below concerns real arithmetic with this **discrete** evolution.

There are two writings, like and opposite, and $2^9$ choices of thermal signs for each. A switch negates all stretches and speeds of one internal branch after the cut. Let $a,c$ be the original writer signs multiplied by the switches on A and C respectively.

| Original writing | If $a\ne c$, upper bound for every future load magnitude | If $a=c$, lower bound on the largest free magnitude by 128 |
|---|---:|---:|
| Like | 1.461832 | 1.572757 |
| Opposite | 0.665467 | 1.863290 |

**There is a first contact exactly when the corrected end signs agree.** The result covers 256 silent and 256 active choices for each original writing. Only the absence statement needs an infinite horizon. The table establishes contact. The kinetic work, signs of departures and remaining displacements in [the machine](OPERATION.md) come from loaded runs.

## Remove what cannot move B

Before the first compression the slider speeds are zero. The free and loaded calculations therefore agree. A first *strict* gap crossing in the free calculation would also engage a contact. The scalar implicit solve cannot move the answer back to the gap with zero force since its unchanged free trial lies strictly beyond it.

Reflection about B commutes with each pass. The B and load coordinates are even. The odd projection of any initial state is invisible there. For $a\ne c$ the two long end columns therefore drop out. The opposite preparation also has a zero central column. In that case the remaining six small columns have energy norm at most 0.665467, sufficient even at intermediate turns.

For like writing the norm of the remainder can reach 2.150963. Fix the global sign of the B column. Each mirror pair of small columns enters its even projection with a weight in $\{-1,0,1\}$. Each reading is linear in these three weights. An absolute value over the cube is bounded by its maximum at the eight corners. The same corners work for all dates.

## An upper bound without a last date

Use the energy inner product, the free tick $U$ and the unit vector $w$ of load extension. Both passes and their product preserve this inner product. For $P=(I+U^{80})/2$ and $M=(I-U^{80})/2$,

$$
\langle Pu,Pv\rangle+\langle Mu,Mv\rangle=\langle u,v\rangle.
$$

Both operators commute with each other and with $U$. Apply the identity twelve times to $w,U^n z$, group equal products, then use Cauchy–Schwarz and orthogonality. Writing $F_j=P^{12-j}M^j$ gives

$$
|\langle w,U^n z\rangle|
\le \sum_{j=0}^{12}\binom{12}{j}\lVert F_jw\rVert\lVert F_jz\rVert .
$$

The right side contains no $n$. At the eight corners the largest enclosed value is **1.448926**. The first and last half passes can each change the load extension only by the displacement of B. Its speed is bounded by the norm divided by $\sqrt8$. Every intermediate reading is within one such half pass of either the preceding or the following full tick. The excursion allowance is at most $R/(64\sqrt8)<0.006R$ for norm $R$. Upward rounding gives 1.461832. No first compression can occur.

For the other half of the masks the argument is finite. Propagate the nine isolated columns for 4,096 ticks, superpose each signed combination, find its peak absolute extension and take the smallest such peak. Subtract the sum of the nine coordinate error budgets before restoring the physical launch amplitude. The lower bounds in the table exceed 1.5. The actual first contact can be earlier than the free peak.

## Arithmetic enclosure

The [standalone program](../../tools/murmur/forever.rs) uses signed `i128` with overflow checks. The unscaled launch has speeds $+1,\pm1$. Its energy norm is $\sqrt2$. The unit reading has norm one. In ordinary stretches and speeds the squared norm is $\sum_i(k_i x_i^2+m_i v_i^2)$, where $x_i$ now denotes a stretch. The scale is $Q=2^{52}$. All masses, stiffnesses and durations are dyadic.

1. For a single turn let $b=Kh^2/m\le1/32$. The coefficients of $v'=Cv+hSF/m$ and $\Delta x=hSv+h^2DF/m$ are $C=\cos\sqrt b$, $S=\sin(\sqrt b)/\sqrt b$ and $D=(1-C)/b$. Here $F$ is the initial net force. The program generates terms $b^j/(2j+l)!$ for $l=0,1,2$ through $j=8$. Alternating tails are below $1/Q$. Each positive term recurrence loses less than $2/Q$ including the attenuated preceding error, so $20/Q$ encloses each coefficient error.
2. Suppose the norm of the approximate vector is at most two. Then $|v|\le4$, $|F|\le 2\sqrt{22}<10$, $h\le1/32$ and $m\ge1/4$. Including signed divisions towards zero gives at most $107/Q$ for velocity error and $6/Q$ for displacement error. The affected norm is bounded by $\sqrt{8(107)^2+22(6)^2}/Q <512/Q$.
3. There are fewer than 464 turns per tick. Orthogonal transport preserves prior error. Projection and sign changes do not increase it. Each filter averages two vectors with weights of absolute value one half. A rounded half sum costs less than $100/Q$ in norm across all coordinates. Even $464(1024+4096)512/Q+12(100/Q)<10^{-6}$. The longest filter path adds only 960 ticks after the cut. This also keeps each intermediate norm below two by induction.
4. Integer square root with an upward allowance and two final millionths cover truncation and accumulated error. The active bound debits nine millionths before scaling. Multiply upper bounds by 4.473 and lower ones by 4.472 to enclose $\sqrt{20}$. The printed units are millionths.

These estimates control the finite calculations **used in the inequality**. They give no perpetual guarantee about iterating a floating-point program without bound. Use [the overflow-checked command](CHECKS.md).

## A second, numerical estimate

A [different partition](../../research/aether-murmur/examples/murmur_limit.rs) uses a sine window $c_j$ with $\sum c_j^2=1$. Apply a unitary discrete Fourier transform to the sequence $c_j U^{j r/4}v$ for rate $r$. Parseval gives the same inner-product identity, now with one term per frequency. Compute powers from autocorrelations, combine conjugate bins and sum products of the two lengths. Add the angle of the first half pass times the norm for intermediate turns.

For the default like remainder, the largest [estimate](ceiling.csv) drops from 1.442404 at length 64 to 0.845711 at 2,048. Across both orders and three rates the largest at 2,048 is 0.866596. [Bin powers](spectrum.csv) are supplied at length 256. These floating-point diagnostics illustrate the weak overlap. Only the independent integer calculation above certifies the stated standard case.
