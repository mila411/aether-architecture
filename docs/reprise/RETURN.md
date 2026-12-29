# What comes back through the seat?

[Reprise](README.md) · [Replay](index.html#return) · [Swap](index.html#swap) · [Mechanism](MECHANISM.md) · [What stays behind](RESIDUE.md)

## A paid distinction, its loss and its return

All event dates here are in **sections** on the original mesh of 64 sites per unit. Divide by 64 for time. An integer section is a sample after an integration step. A fractional section gives the time of an event inside a step. The one initial pulse continues around the apparatus. The lamp absorbs the first distinguishing part at 1458 and the last part of that burst at 1495. It absorbs nothing from 1496 through 1973.

Put a mass of one at the receiving fork with $k=0.45$, $b=3200$, no friction and unit restitution. The design uses the two known impact times and energies from [Witness](../witness/POINTER.md). We selected these constants to test a possibility. See the [first plan](PROTOCOL.md).

| Spring on the road | First press | Pointer hits mass | Kinetic energy received | Pointer seats | Mass pays back | First clear sign |
|---|---:|---:|---:|---:|---:|---:|
| Throughout | 600 | 1796.910713 | 2.465737 × 10⁻⁴ | 1955.864125 | 1963.523355 | + at 1964 |
| Removed at 686 | 600 | 1796.910769 | 2.468227 × 10⁻⁴ | 1955.864182 | 1963.487583 | + at 1964 |
| Fitted at 728 | 1049 | 1664.584126 | 5.335235 × 10⁻⁸ | 1823.537538 | 1964.123111 | − at 1967 |
| Never present | — | 1663.482072 | 1.664497 × 10⁻⁷ | 1822.435484 | 1962.622344 | − at 1964 |

The question at the pointer is binary. Did the extra spring compress **early**? The earlier compression sends the later, stronger blow. The presence of a spring at the time of the answer is a different question.

After the original strikes both the removed and late observers have the same drive geometry and exact positive zero in all eight local coordinates at **1956–1963**. Count both shaft speeds, the position and velocity of the pointer and the position and velocity of each rubbing hand. No threshold enters this equality. All four instruments agree at **1956–1962**. At 1963 the bare pointer is already moving. Those statements can be checked sample by sample in [the trace](trace.csv).

The mass keeps moving while the pointer is still. At 1956 the removed recipient is at $y=-0.002596647$ and $u=+0.02214810$. The late recipient is at $y=+0.0000414100$ and $u=-0.000325474$. Neither knows a section number. The first charged return takes the entire remaining energy out of a matched recipient. Both pointers clear the reading threshold from **1967 through 1973**, as do the other two preparations. For a unit pointer on its spring, $|x|\ge10^{-5}$ implies at least $2\times10^{-11}$ of elastic energy. This is a lower bound used by the bench. No further device reads that strain in this model.

## Exchange the recipients

Keep copies just after 1956. Exchange only $(y,u)$ between equal recipients. Leave each lamp's recoil, the two rotor pairs, pointer, hands and guide in place. In the continuation below suppress every subsequent absorption. Each column gives $x$ at 1967.

| Resting observer | Mass from the removed road | Mass from the late road |
|---|---:|---:|
| Removed | +0.001219119821 | −0.000014681701 |
| Late | +0.001219119821 | −0.000014681701 |

In the off-diagonal trials the instrument moves as if it had experienced the **donor's** history. The apparatus does not establish that this past belonged to the receiving observer. On the diagonal the ordinary continuation leaves both bodies and their light together.

[Twenty continuations](cross.csv) cross two hosts, two donors and five operations. With each host's ordinary light, identical light from the removed road, or no later light, the pointer follows the donor at 1967, 1973 and 2020. Invert both coordinates on the donor at constant energy in darkness. Every one of those offsets reverses. Remove only the return contact in darkness. All four readings stay zero. At 2020 the reference shaft is moving in both illuminated controls and still in the dark ones. The light intervention matters to the lamp.

Two more controls address different causes. The absorbing stop turns the strike into heat before the mass moves and reproduces [Witness's flight brake](../witness/RETURN.md). The open seat allows the same incoming transfer to the recipient. Its centre crossings cannot pay the observer. An ordinary return requires both contacts.

## Why a nonlinear spring helps

The two strikes are separated by 132.33 sections. A linear recipient at fixed mass needs $\pi\sqrt{M/k}$ to travel from the centre back to the centre. The two first returns would still be 132.33 sections apart. The old common rest lasted only 18 samples. At $k=0.45$ the late road returns at 1964.312 and the removed road at 2096.639, after the next absorption.

For the frictionless, matched oscillator use $y=A\sin\theta$ in the time integral at energy $E$. Its half-period is

$$
H(E,b)=2\int_0^{\pi/2}\frac{d\theta}{\sqrt{k+d(1+\sin^2\theta)}},
\qquad d=\frac{\sqrt{k^2+4bE}-k}{2}.
$$

The larger displacement makes the return faster. The same force law shortens the strong trip much more than the weak one. Adding $64H$ to the [old impact dates](../witness/throws.csv) at $b=3200$ predicts 1963.515271, 1963.479494, 1964.120379 and 1962.619599 in table order. For the removed road, using one, two, four and eight mechanical subdivisions gives 1963.487583, 1963.481520, 1963.480002 and 1963.479621. The optical mesh stays fixed in this comparison.

For the first return at section $t$, the free pointer needs another

$$
\frac{64}{\omega}\arcsin\!\left(\frac{10^{-5}\omega}{\sqrt{2E}}\right),\qquad \omega=\sqrt{0.4}
$$

sections to clear the mark. Demand that every first crossing be strictly later than 1956 and that all signs clear by 1973. In this short interval none of the strokes has time to seat again. The [continuous calculation](../../tools/reprise/limits.rs) places the allowed cubic coefficient approximately in $[2460.85249,3961.00911)$. These dates refer to the known incoming strokes and to the bench reading at integer sections.

The [discrete scan](changes.csv) catches the edge of that calculation. At 2461 the removed instrument clears by 1973. The continuously present spring misses the threshold with one mechanical step per optical section. At 3961 there is just one common still section. At 3962 the removed mass crosses at 1955.999913, before the common sample. At 4000 it crosses at 1955.669974, before even the pointer at 1955.864182. The next crossing at 2114.429228 has the wrong sign.

| Vary by itself at mesh 64 | Tested values | Four-history passes |
|---|---:|---:|
| Cubic stiffness | 261 | 61 |
| Linear stiffness | 151 | 21 |
| Mass | 121 | 44 |
| Restitution | 101 | 25 |
| Friction | 296 | 7 |

Values include a repeated reference across families. These counts describe the chosen points. They do not estimate a probability.

## The same expense can erase the difference

For an elastic strike against a resting mass the received fraction is $4M/(1+M)^2$. Both $M=1/2$ and $M=2$ take $8/9$. They leave opposite pointer velocities relative to the incoming direction. They also have different return times. The work transmitted in each later successful crossing is one ninth of the previous payment when intervening passes lose no energy.

On the removed road at double mass the initial blow arrives at 1796.910769. The recipient crosses an empty seat at 2038.432548. The pointer arrives at 2043.294906. The first return at 2279.954331 drives the pointer in the **negative direction**. It moves in the positive direction at 2633.214367, then in the negative direction at 3044.626224. All three supply positive work, respectively $1.95020\times10^{-4}$, $2.16689\times10^{-5}$ and $2.40766\times10^{-6}$. The original spring had already left at 686.

[Compare all contacts](index.html#events) through time 48 on 320 paid preparations. The remaining 12 had no incoming strike.

| Material | 179 negative incident velocities | 141 positive incident velocities | Empty passes in total |
|---|---|---|---:|
| Half mass | + − + | − + − | 960 |
| Equal mass | + | − | 0 |
| Double mass | − + − | − + − | 179 |

At double mass all 320 sign strings coincide. A reader issuing a credit for each positive stroke credits every road exactly once, even all 80 roads with no extra spring. Magnitudes, dates and misses remain distinguishable. Giving a reader just the signs is a restriction of its access. Removing all subsequent light after the first distinguishing burst in [960 paired runs](../../research/aether-reprise/tests/dark.rs) changes the final axial momentum every time. The guide and both oscillators' positions and velocities agree at every later sample within each pair.

## The cost of faithful transmission

The matched device sends back the opposite of every actual incoming velocity sign on its first pass, even for a mistaken observation. Among 320 strikes, 223 had the expected direction. All 97 mistakes travel too. The [joint test](PROTOCOL.md) passes on **9 of 83** settings. These are precisely the nine with four correct incident directions. They are base 56, 64 and 72, tap4 at 32, dose2, dose3, tap2 and tap3 at 64, and dose4 at 128. Mesh refinement alone does not make the test pass.

The half mass passes the same nine first readings and repeats them with contradictions. The linear, double, stiff, soft, mixed, hold, open and absorbing variants all pass zero. Quiet, a first useful answer, the meaning of that answer and the number of times it is paid are separate properties. [Explore all ten devices](index.html#atlas) or [inspect the windows](windows.csv).
