# A delay written in the dark

[Drum](README.md) · [Replay](index.html#dark) · [Try the edges](index.html#strip) · [What a retry can do](RETURN.md)

## What the instrument takes

Bring a second skin into contact with the first along $|x|<1$. The passive resistance has strength 4 and yields beyond relative speed $1/8$. Each step transfers a local amount of work given by the [bridge law](MEDIUM.md#the-two-skins-share-a-load). Away from contact both skins carry their own motion around the ring.

An exterior [recorder](../../research/aether-drum/src/marks.rs) groups consecutive steps with positive work anywhere in the strip. The first step with zero work closes an episode. Sum the work at each position and send the centre of that distribution to a reader. Width is the root mean square distance from that centre. The recorder and its stored profile belong to the laboratory. No previous work is fed back into a force threshold.

The [reader](../../research/aether-drum/src/main.rs) receives two **ordered positions**. It has no clock input. It assumes a calibrated speed of one, a centre, an orientation, an initially quiet ring and the correct two episodes. The recorder uses simultaneous samples across the strip and remembers when it started reading. The distinction matters.

## Why this load?

The choice followed exploratory measurements. In the [six-unit budget](budget.csv) a quarter dose at one spot gives an unloaded peak speed 0.08621938 in the strip. Two meeting pulses give 0.17237269. We set the yield between the two. A linear load reacts even to individual pulses. At 0.2 the selected pair cannot drive it.

| Preparation | Light | Work by 6 at the chosen yield |
| --- | ---: | ---: |
| Neither spot | 0 | 0 |
| Left only or right only | 0.25 | 0 |
| Both together | 0.5 | 0.000373723605 |
| Right one unit later | 0.5 | 0.000373723605 |
| Right three units later | 0.5 | 0 |
| One spot with double energy | 0.5 | 0.000983348851 |

One stronger wave defeats any interpretation as a general coincidence detector. The source pays 0.500244140625 for a half unit of field energy. In the two standard preparations the nearest optical footprint lies entirely outside the strip. Some edge trials deliberately violate that condition.

## A difference and a sum

Place spot centres at $s-a$ and $s+a$ with $a=2$. Let the right spot start $g$ units after the left. While the two paths remain separate, the short-path moving wave peaks meet where the two travel times compensate the delay. The other pair of waves approaches from opposite directions after taking the long paths.

$$
x_1=s+g/2,\qquad x_2=s-g/2,\qquad
g=x_1-x_2,\qquad s=(x_1+x_2)/2.
$$

The first two expressions predict **centres of work** when the incident profiles are identical up to translation and reflection, both meetings fit inside the strip, and nothing else can reach the load during those episodes. Reflection exchanges the two travelling profiles around each meeting point. An uncut, symmetric local response then has that point as its energy centre. At the sampled level a reflection must preserve the grid. The formulas are tested below, including where these hypotheses fail.

With $s=0$, $g=1$, $n=64$, and circumference 16, the last optical output leaves by $111/64=1.734375$. Nothing has paid at the decision cut of 2.

| Work episode | Interval of positive steps | Centre | Work |
| --- | --- | ---: | ---: |
| First | $[2.75,2.96875)$ | +0.5 | 0.000373723605 |
| Second | $[14.75,14.96875)$ | −0.5 | 0.000373723605 |
| Third | $[18.78125,18.96875)$ | +0.5 | 0.000113007365 |

The separation of the first two starts is $L-2a=12$. [Changing a path](limits.csv) changes the interval. A cut at 2.875 finds an open episode and no completed marks. At 14.875 only one has closed. [By time 64](strip.csv) eight have closed. There is no implied stopping time for all future work.

## Two kinds of silence

**Did the optical return carry the result?** Keep the original pair and remove the load. In [witness.csv](witness.csv), all 2,048 outgoing nonzero samples match by tick, position and signed amplitude bits at $n=64$. Zero sites are implicit. By time 16 the loaded skin has paid 0.00074744721 and the free one zero. In the default run the load first acts after the entire output has left. A different, linear load starts acting at 0.765625. Even there no disturbance from the strip gets back to an illuminated spot in time. The movie remains the same.

**Did the first mark carry the delay?** Change the preparation. Put the two spots at $-1.5,+2.5$, both starting at 0.5. At each position in the strip, the time of arrival of each inward characteristic is unchanged. For example the left wave covers half a unit less and starts half a unit later. The local equations with the same incoming waves give the same response. The outward waves have taken different paths.

The laboratory compared both travelling components on each skin after propagation, the front midpoint speed and the local work on every step. On 128 sites for 816 steps this gives **626,688 equal binary64 values**. No light or optical impulse enters the strip. The first differing step begins at 12.75. The second mark of this world is at $+0.5$. An optical movie from outside would have distinguished the preparations earlier. Their two port totals agree.

## Where the instrument fails

The [survey](survey.csv) scans 17 delays from −2 through +2 and nine shifts from −1 through +1, both in quarters. It stops at 18. At each of 16, 32 and 64 sites per unit the same split occurs.

| Result at each resolution | Rows out of 153 |
| --- | ---: |
| Both errors below $10^{-12}$ | 57 |
| Two positions and an incorrect answer | 44 |
| Only one completed mark | 52 |

The 57 successes on this particular grid satisfy $|s|+|g|/2\le0.875$. This is an observed boundary for these preparations. The threshold was chosen after looking at isolated and paired peaks. The survey includes positions at which light touches the strip.

* Shift the one-unit delay to $s=0.35$. At 64 sites per unit the inferred shift is 0.34997780. The centre lies between the reflection symmetries of the grid.
* At $s=0.45$ both nominal centres are inside. The work profile is clipped. The inferred delay is 0.98848839 at 64 sites and 0.98850940 at 256. At $s=1$ the first meeting misses. A later meeting near the displaced source supplies the second position and the reader reports a shift of −0.231913.
* At zero delay and shifts 1.09375 and 1.1015625 both positions read 0.9921875 exactly. Only the last site pays. The work differs. Both preparations put some light on the strip.
* Keeping the total price and giving the left source 25% more than its nominal dose and the right 25% less changes the estimate of a one-unit delay to 0.98999239.
* Start reading the original pair one mark late. Positions two and three are **exactly** the first two positions of the opposite order. [Try it](index.html#late-reader). Work and elapsed times could distinguish this pair. In a [different comparison](RETURN.md#the-short-ring) even those records agree.

The construction turns delay into a spatial record in an otherwise unilluminated region. The remaining gift is the laboratory's ability to identify which transfers to compare.
