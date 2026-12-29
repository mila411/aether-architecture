# What ended the last stroke?

[Coil](README.md) · [The dark strip](DARK.md) · [Saved states](tail_inputs.csv) · [Certificates](certificates.csv) · [Finite cycles](cycles.csv)

There are two ways to say that no work remains. A drawer can contain no more energy. A hand can also be too large to take what is left.

## A state with a future we can bound

Take the section of the two skins after all the light has left. Read each of the four binary64 values at a site as an **exact real number**. The calculation below begins there. No claim is made that an exact-real evolution from the original lamp would reach that particular section.

Write $R_i$ and $L_i$ for the right and left characteristics of the front **minus** their counterparts on the back. With no pressure, a crossing at site $i$ and future step $j$ has the free relative speed

$$
v_{ij}=R_{i-j}+L_{i+j},
$$

with indices modulo $16n$. Consider only the strip $7n \le i<9n$. Enumerate one whole period. There are $32n^2$ pairs to check. No look-ahead from this calculation enters the dynamics.

For the weak load let $y=1/8$, $\gamma=4$ and $\lambda=\gamma/(n+\gamma)$. Ask for three things.

1. Every active crossing of the free waves is positive. Its excess $\delta=v-y$ is strictly positive. No two such crossings use the same right characteristic or the same left characteristic.
2. Every other crossing is at most $y$. Even if each participating ray were to lose half of its entire assigned excess, their sum would stay at or above $-y$.
3. There is at least one active crossing and at least one idle step in the period.

The kick at one positive crossing reduces **each** relative characteristic by $\lambda\delta$. Each sees its assigned positive crossing only once per circuit. Their next excess is

$$
\delta'=(1-2\lambda)\delta=\frac{n-4}{n+4}\delta .
$$

Since $n>4$, it stays positive. The sum of all reductions of either characteristic is $\delta/2$. This proves the bound used in step 2 by induction. No secondary crossing can activate and no active one disappears. The idle steps recur too. Hence there are infinitely many separated episodes in this continuation.

There is a finite bill. Sum $h\lambda\delta[y+(1-\lambda)\delta]$ over the geometric sequence of excesses. Each independent crossing contributes

$$
W_\infty=h\left(\frac{y\delta}{2}+\frac{\delta^2}{4}\right).
$$

Any fixed positive price per operation therefore admits only finitely many operations. For example, the state at $n=32,t=512$ has four independent crossings at two steps of every 512-step circuit. The whole future costs about $5.66\times10^{-9}$. A counter willing to take any positive payment could keep counting forever.

## How the test could fail

[The checker](../../research/aether-coil/src/tail.rs) encloses every stored number between consecutive multiples of $2^{-96}$ by scaling by an exact power of two and taking the floor and ceiling. It then uses signed 128-bit integer sums, differences, comparisons and outward rounding of the half excess. The input guard $|u|\le 2$ leaves ample headroom. No decision about yield depends on the printed decimal approximation to the future bill.

A failed test leaves the continuation open. At $n=32,t=64$ a positive crossing could borrow a characteristic from another one. The [table](certificates.csv) keeps 22 conflicts. The same obstruction is present at $n=64,t=512$. At $n=64,t=1024$ it has gone. At $n=64,\gamma=96,t=24$ there is no active crossing at all. The margin below yield is about $2.14\times10^{-5}$. Since there can be no further pressure, the quiet free orbit is the actual future for this saved state, even in real arithmetic.

## The other continuation

Continue the ordinary Rust run, including binary64 rounding of every kick. Compare all the bits of both skins one complete period apart after optical extinction. Steering bodies still moving in the dark cannot emit or act on the skins in Coil. Matching elastic sections suffice here.

* At $n=16$ and $32$ the weak load falls silent after 142 and 270 closed episodes. The $n=32$ state above lies on this same computed path.
* At $n=64$ and $128$ the first repeated sections in the sampled search still contain two nominal work episodes per circuit. The skins return to exactly the same bits. Treating every nominal reading as a paid operation would allow an external counter to keep collecting against an unchanged state.
* On each of these four grids exactly 16 episodes through the comparison cut reach $10^{-6}$ each. The [individual records](decay.csv) are available below that price as well.

A positive formula can fall below the resolution of the operation meant to pay for it. [The solver](../../research/aether-coil/src/lib.rs) marks a local debit as unresolved when all four stored characteristics keep the same bits. At $n=64$ the entire $1.27553\times10^{-20}$ reported on the repeated circuit is unresolved. The [finite cycles](cycles.csv) report both the nominal work and this diagnostic on one extra circuit. A tiny error in the global energy sum alone would not catch this failure.

The [independent replay](../../tools/coil_dark.rs) keeps each characteristic in its starting slot. Instead of rotating the arrays in memory it calculates which two slots a site sees. Starting with the earliest dark section of each run it checks the later exported sections bit for bit, the start and size of every subsequent transfer episode, and the end of the search for a repeated circuit. It then checks **every kick** of one further circuit for any change in the four stored numbers. Across five preparations this covers 706 acoustic circuits including the five final replays.

For the saved $n=32,t=512$ state the [archive check](../../tools/check_coil.rs) also bounds the cost without computing any floating-point work. Each excess is at most $2^{-18}$, so $1/16+\delta/4\le65537/2^{20}$. If $U$ sums the four upper endpoints in integer units of $2^{-96}$, the checked inequality $10^9\cdot65537 U <6n\cdot2^{116}$ gives $W_\infty<6\times10^{-9}$ for all four crossings together.

The two calculations concern the same saved numbers and different rules for the next addition. They say nothing about a limit with infinitely many sites or the existence of such a medium in nature.
