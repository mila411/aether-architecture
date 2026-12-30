# The wave from the foot

[Notebook](README.md) · [Shorten a wave](index.html#flight) · [Follow the return](index.html#return) · [Material and bounds](MECHANISM.md) · [Trial definitions](../../research/aether-trestle/src/bench.rs)

## Leave the direct wave in the world

The selected mechanical step is 1/256 time unit. Count from the first impact at A. B's second mass drives a direct line to C. The two feet share another line with the same transit time. Both take 2,048 ticks.

| Tick | Event in `cut` | What is still possible |
|---:|---|---|
| 673 | The stroke first reaches B. Both routes begin carrying motion. | C is still at rest. |
| 688 | The direct line releases at C. | Its contents remain in flight. |
| 694 | The hand at B first registers a mark against its foot. | The gap against its ruler has already crossed on 693. |
| 720 | The feed from A releases at B. | The feed and A retain their own motion. |
| 726 | B measures +2.23739 relative to the foot. | Its first positive excursion has reached its maximum. |
| 747 | B still measures +1.90447. | This is the latest emission that could help C's first hand mark. |
| 766 | The hand against the ruler at B reaches +4.30620. | The hand spring is already relaxing. |
| 775 | The hand against the foot at B falls to +0.97761. | The other scale still reads +4.27300. |
| 934 | The hand against the ruler at B goes blank. | The earliest waves are still travelling. |
| 2,721 | Both leading waves reach the far ends. | The direct wave reflects. Only the foot loads C. |
| 2,795 | The C hand registers a negative mark. | The last 28 emissions of B's retreat cannot have arrived. |
| 2,818 | The gap at C first shows a mark. | Five emissions still cannot have arrived. |
| 2,823 | The sample sent on 775 reaches C. | Both marks have already appeared. |

The oscillators cannot see this table. Releases occur before contact on their named ticks. The laboratory supplies both releases. [Saved motion](traces.csv) · [Event times](runs.csv) · [All meshes](release.csv)

## Did the springs do any work?

Take just the samples sent from 727 through 775 inclusive. The hand spring at B shortens on all 49 steps. There is zero incident component at every B port. Throughout the interval the hand itself still has **positive** lab velocity. The foot outruns it. The second spring is pulling the other way.

| Quantity | Nominal value in units of $10^{-9}$ |
|---|---:|
| Foot kinetic energy at the hand's peak | 1.211753 |
| Hand spring work on foot | +7.254344 |
| Both foot springs together | +6.684319 |
| Both dry contacts together, work on the foot | −0.507556 |
| Foot kinetic energy at the blank | 0.540452 |
| Numerical loss on the foot | 0.007254 |
| Emitted wave energy $W$ | 3.420404 |
| Viscous loss at the emitting joint | 3.420404 |

The two spring rows overlap. The hand contribution can be [reconstructed](../../tools/trestle/reaction.rs) from the midpoint hand extension and new foot speed. Work on one mass can have either sign even for a contact dissipating energy in total. The balance is

$$
K_{\rm peak}+W_{\rm springs}+W_{\rm dry}
=K_{\rm blank}+N_P+2W .
$$

Here $W$ is half the load on the foot because the emitting port has no incident wave and emits $b=v_P'/2$. Both energy and momentum are charged at the source. [49 steps](retreat.csv) · [Whole apparatus](costs.csv)

### Could a coasting foot alone have done it?

Use an **initially resting C**, a single incident train through the support and no subsequent return. For incoming velocity $a$ and receiver speed $v$ the work per step is bounded above by

$$
hZ(av-v^2/2)\le hZa^2/2.
$$

To get the hand to magnitude $\theta$ costs at least $f_H\theta$ of dry loss. Minimizing spring energy over the free second displacement at $|x|=\theta$ costs at least $k_{\rm eff}\theta^2/2$, where $k_{\rm eff}=k+cl/(c+l)=7/48$. Receiver kinetic energy, second-slider friction and numerical losses can only add to the bill. The emitting foot has to pay at least

$$
4(f_H\theta+k_{\rm eff}\theta^2/2)
=2.4291667\times10^{-9}.
$$

Its kinetic energy at 726 covers less than half. Give a free foot precisely that starting speed and the same impedance. Advance it under its port load alone for 49 steps, then feed its emissions to a fresh C. That hand reaches only 0.24932 marks in magnitude. The true isolated train leaves −1.40708. The foot gained work during the retreat. There was no need to take energy from a stored record of the work.

This inequality concerns the isolated train and the hand spring. Ordinary C has already received earlier samples when the first one from this interval arrives. Its final reading also includes later influences. The isolated gap never reaches one mark.

## Which samples matter?

The controls use the dates measured **once** on the intact positive stroke. During each selected update the contact pays the normal price. A matched laboratory load takes any removed component after emission. Later returns may differ. The controls are interventions on copies, with no endogenous gate for admission.

| Case | C first hand mark | Hand at 64 | Gap at 64 | Change |
|---|---:|---:|---:|---|
| `cut` | 2795 | −1.60889 | −1.11123 | Whole support wave |
| `omit` | none | −0.37934 | −0.25061 | Remove the retreat |
| `only` | 2807 | −1.40708 | −0.82896 | Admit only the retreat, continue collecting |
| `flip` | 2818 | +1.10608 | +0.03872 | Reverse only the retreat |
| `split` | none | 0 | 0 | Separate the two foot spans |
| `absent` | 2795 | −2.01769 | −1.49059 | Remove the entire direct line, including its load on B |
| `reverse` | 2795 | +1.60889 | +1.11123 | Reverse the initial velocity |
| `balanced` | 2795 | −1.59880 | −1.10729 | Add the balancing foot impulse at A |
| `attached` | 2796 | −1.40688 | −0.89865 | Leave the direct line attached |
| `direct` | none | 0 | 0 | Keep only direct communication, retain both half supports |

The `attached` gap crosses at 2,819 and returns to blank on 2,965. Leaving out an entire path changes the emitter's load. This explains the need for a separate wave removal at fixed load.

At nominal resolution [the 50 prefixes](prefix.csv) include the empty one. Send from tick 727 through 756 and then admit nothing more. C settles at −0.97100. Include tick 757 and it settles at −1.00198. The hand at B still has **1.59363** marks at that earlier cutoff. Local dry-force margins cover every subsequent zero-input step. The first sufficient prefix is specific to this mesh, this threshold and an isolated train.

### Refining the retreat

Use the peak and blank measured on each mesh. The time interval between the latest possible cause of C's first hand mark and B's first loss is $(t_{B,0}+L/h-t_{C,1})h$. Here $L=8$ is the travel time at unit speed. Compare the [emitting foot](release.csv) with the [full receiver histories](runs.csv). Time is in simulation units. The energy ratio is dimensionless. Displacements are in marks.

| $q$ | Time still missing | Foot energy at hand peak / minimum | Largest coasting excursion | C, whole train at 64 | C, isolated at 64 | C, omitted at 64 |
|---:|---:|---:|---:|---:|---:|---:|
| 2 | 0.10938 | 0.47418 | 0.22390 | −1.56086 | −1.36765 | −0.36773 |
| 4 | 0.10938 | 0.49883 | 0.24932 | −1.60889 | −1.40708 | −0.37934 |
| 8 | 0.10938 | 0.51180 | 0.26285 | −1.63378 | −1.42757 | −0.38258 |
| 16 | 0.11133 | 0.51845 | 0.26981 | −1.64666 | −1.44268 | −0.38355 |
| 32 | 0.11182 | 0.51988 | 0.27223 | −1.65307 | −1.45423 | −0.38033 |
| 64 | 0.11230 | 0.52157 | 0.27401 | −1.65649 | −1.45925 | −0.38018 |
| 128 | 0.11230 | 0.52242 | 0.27490 | −1.65821 | −1.46058 | −0.38032 |

One numerical detail fails immediately under refinement. The starting kinetic energy is less than **half** the required minimum at $q=4$ and slightly more than half at $q=8$. It remains insufficient in all seven trials. In all seven, C's first mark comes too early to report B's first loss, and the isolated and omitted waves leave C on opposite sides of clearance. This comparison does not extrapolate to a continuous limit.

## The receiver writes back

Rebuild the apparatus. `round` has **no direct line**, both primary joints remain attached, and the dry limit on C's ruler is $1.9375\theta$ in force units. Everything starts empty except for the paid stroke. No interval, selector, timer or comparator drives the ordinary run.

1. B loses its hand mark on tick 792. The disturbance first reaches C's foot on 2,721. The C hand crosses on 2,790. Its gap stops short, at −0.96506.
2. Compare with a copy collecting every C-to-B emission through 4,096. The first difference reaches B on 4,769. The first forward component that distinguishes the two copies reaches C on 6,817. The gap itself first differs on 6,871.
3. On 6,893 the complete gap reaches −1. The copy without the first return stays blank. A hand already carrying a mark has used a remote piece of its own reaction to move the other reading across clearance.

[Recorded flights](loop.csv) · [Seven resolutions](round.csv) · [Future bands](bounds.csv)

| Case | C hand at 64 | Gap at 64 | First gap mark |
|---|---:|---:|---:|
| `round` | −2.51402 | −1.05026 | 6893 |
| `no_return` | −2.42727 | −0.96506 | none |
| `negative_return` | −2.32747 | −0.88941 | none |
| `bridge` | −2.42727 | −0.96506 | none |
| `no_retreat` | −0.66260 | −0.22415 | none |
| `two_lines` | −2.31565 | −0.90045 | none |
| `quiet_line` | −2.77952 | −1.56890 | 2847 |
| `drop` | −2.41964 | −1.02128 | 6900 |
| `line_alone` | 0 | 0 | none |
| `opposite` | +2.51402 | +1.05026 | 6893 |

`bridge` removes B's emissions on ticks 4,769 through 5,376, in the complementary direction. `no_retreat` removes the original retreat of this apparatus, 727 through 792. `quiet_line` leaves both direct contacts in place and absorbs the first 2,048 emissions on the direct line. `drop` releases the direct line at C with the near load still present. `line_alone` separates the support. Circuit topology, the load and the wave on the extra path affect the result separately.

The ordinary circuit can hold a delayed sign of a physical return. Another preparation can give the same sign on its first flight. The intervention establishes a causal dependence in one apparatus. Reading a sign alone gives no identification of its cause. [How narrow is this effect?](SEARCH.md)
