# Heat keeps a relation

[Skein](README.md) · [Replay](index.html#heat) · [Prepare a probe](../../research/aether-skein/src/probe.rs) · [Measurements](reach.csv) · [Next · the physical press](PRESS.md)

## Which past?

Take two equal-length arms. Start the outer contacts at $(-4,-4)$ or $(-4,+4)$, each prepared with its contact force cancelling the return spring. The centre is cold and at rest. Both preparations cost 20. The first will be called aligned, the second opposed. The only intended distinction is the relative sign. All positions refer to relative motions of paired masses.

In the aligned case, equal signals reach B. Its drive $2Z(ab-cb)$ vanishes exactly under symmetry. B can remain completely unheated while its neighbours lose energy. In the opposed case B can take work. Dissipation in the line is quadratic in the local difference of incident samples. Two equal input budgets need not leave the same pattern. Under fixed travel, reversing the signs of **all** mechanical amplitudes changes the signs of the elastic signals and leaves every thermal increment unchanged. A heat-only instrument then loses the absolute sign by construction. Compression-dependent transit need not have that symmetry.

## Erase every signed mechanical sample

At 64 the ordinary `warm` chamber in the two cases already has too little mechanical energy to make another mark. At $q=32$ the largest future bound for either case is 0.004304 rounded up. Zero every displacement, velocity, elastic state, delay state, local response and contact heat. Leave only the path heat. This is an intervention, external to the normal chamber step. There are now **no** travelling samples at all. A zero input would leave it there.

Give B a speed of $89/16=5.5625$. Its mass is 1. The work costs 15.470703125. Look for eight units. The read measures the peak magnitude of $p_B=y_B-e_B$ and the first crossing of 1, if any. In the intact case the same velocity increment adds the kinetic cross term $m v_{\rm old}\Delta v$.

| State after preparation | Aligned | Opposed | Meaning |
|---|---:|---:|---|
| Total path heat | 3.00503 | 2.94275 | Aligned has more overall |
| Mean heat density next to B | 0.00000004866 | 0.806353 | Opposed has much more here |
| Peak after keeping the path heat alone | 0.984534 | 1.03135 | Only opposed crosses |
| Peak after levelling each arm to 1.375 | 0.984347 | 1.030168 | Only opposed crosses |
| Peak after flattening each arm at 1.375 | 1.02299 | 1.02299 | Both cross |
| Peak with each arm's own heat spread evenly | 1.02452 | 1.02416 | Both cross |

[Reach rows 1253–1272](reach.csv). The near value averages the last section on each arm. Level exports heat proportionally within each arm to reach a common total. Flat sets the density everywhere to $1.375/3$. After flattening, the reassembled chambers are identical. This is a positive control on the readout and a negative control on historical inference. The work of arranging the auxiliary apparatus and redistributing heat is unspecified. These controls account for the retained and removed energy. They make no claim to be reversible operations available to B.

At all five tested resolutions $q=2,4,8,16,32$ the levelled profile separates the two cases, while the uniform profile gives two crossings. The [heat view](index.html#heat) uses the $q=4$ spatial profile above all five sets of measured peaks. The larger increment $90/16$ also works on the coarse path-only test. At $q=16,32$ even the aligned offset exceeds 1. Heat enabled a particular response. The choice of read strength matters.

## Is it the road or the reader?

Hold geometry fixed. On the $q=4$ path-only test at 64, the two offsets peak at 0.976719 and 1.024822. Reverse the heat profiles and both cross. Remove the feedback of the heat on path mobility while keeping that heat in place. Both peak at 0.932837. Emptying the roads and allowing them to heat up during the read gives 0.974232 in both. Suppressing sensitivity to heat also changes what the probe does to its own future.

Keep all pad heat alone and the opposed case can cross too. A path-only success demonstrates sufficiency in these preparations. It does not establish necessity for an intact chamber. For a test in which both locations matter at once, lower the increment to $87/16=5.4375$ at $q=16$. Start from the opposed history, still with $m=1$ and $Y_0=16$.

| What survives the intervention | Peak offset | First crossing |
|---|---:|---:|
| Nothing | 0.944198 | — |
| All mechanical state only | 0.946941 | — |
| B heat only | 0.994889 | — |
| Path heat only | 0.993423 | — |
| All original state except path heat | 0.997648 | — |
| B heat and path heat, no motion | 1.043824 | 1,046 |
| All heat, no motion | 1.043824 | 1,046 |
| Intact | 1.046537 | 1,040 |

[Joint rows 1065–1072](joint.csv). Dates are steps after the impulse. The centre and the road can make a mark together that neither made alone. No contact has to slide in this example.

## Ledger of interventions

For each read the test is

$$
E_{\rm ready}+E_{\rm export}=E_{\rm before}
+m\Delta v(v_{\rm retained}+\Delta v/2).
$$

Here energy includes mechanical storage and heat. Numerical dissipation accumulated before the intervention has already left the chamber. Fresh energy accounting starts after the new impulse. `Whole` changes only B's speed. The contact material is unchanged unless the press explicitly exchanges its sensitivities.

| Name | Mechanical state | Heat retained | Special operation |
|---|---|---|---|
| `Whole` | All | All | Intact |
| `Motion` | All | None | Export all heat |
| `NoPathHeat` | All | Contacts | Export road heat |
| `NoEnds` | All | B and paths | Library control for exporting heat at A and C |
| `None` | None | None | Start empty |
| `Pads` / `Local` | None | All contacts / B only | No path heat |
| `Both` / `Together` | None | All / B and paths | Keep the named thermal stores |
| `PathHeat` | None | Paths | Unchanged profile |
| `Mixed` / `Reversed` | None | Paths | Replace each arm by its own mean / turn each profile end for end |
| `Level` / `Flat` | None | 1.375 per arm | Proportional reduction / uniform distribution |
| `FixedRate` / `FixedLength` / `Inert` | None | Paths | Disable thermal acceleration / both travel terms / both mechanisms |

The controls with retained motion also retain the causal response state. The old chamber remains untouched. The [probe tests](../../research/aether-skein/tests/response.rs) check the budget, insufficient stock and preservation of the donor.

The observation is conditional on a thermally insulated road. There is no clock keeping a mark alive in a motionless section. There is also no path for the temperature difference to escape. This is the new resource.
