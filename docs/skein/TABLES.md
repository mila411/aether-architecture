# Reading the measurements

[Skein](README.md) · [Regenerate](CHECKS.md) · [Writers](../../research/aether-skein/examples/) · [Independent checks](../../tools/check_skein.rs)

Every CSV has a header. A row belongs to its writer. Join on `id` **only within that writer**, with a special branch key for the complete wave records below. The full-run IDs are stable in a sample. Multiple rows per ID are intentional. These deterministic measurements share many of their initial conditions. Counts describe the recorded cases and samples, never independent trials.

## Units and labels

* `q` or `mesh` is the refinement factor. Divide a step by $64q$ to obtain chamber time. `time`, `horizon` and `prior_time` are durations in chamber units. `n` and event dates are integer steps. A read starts its own relative step count. Index zero denotes the prepared state where present. An event value of −1 means unseen in the stated interval. Negative input signs, signed waves, forces, charges and work are real quantities.
* `a,c` are the end settings in multiples of four. `prior` selects the signed B kick. `cross` and `unwind` instead use the two explicit [earlier setups](../../research/aether-temper/src/cases.rs). Their three zero selector fields are placeholders. `law` and `design` name the [road material](MECHANISM.md) and the [nominal lengths](BOUND.md). A named `keep` is the [state retained at the read](THERMAL.md#ledger-of-interventions).
* A hand is $y$, the elastic part is $e$ and the offset is $p=y-e$. Both marks are scored separately at magnitude at least 1. Peaks are absolute unless explicitly signed. A slide is a nonzero dry increment. In a summary `slip` is its first date. In a time series it is the signed increment itself.
* `mech` includes all three heads and all four mechanical samples per section. `heat` on a road is integrated over both arms unless a location or section is specified. Contact heat includes skin and backing. `lost` is the numerical loss of the contact integrator. `error` is the largest recorded absolute audit residual for that row's designated intervals. The [audit](../../research/aether-skein/src/lab.rs) tests the closed balance, signed strain, road work and two heat balances at checkpoints. The sample tables round quantities independently.

## Release and geometry

| Table | What a row means |
|---|---|
| [fall](fall.csv) | One free history. `ends_blank` starts the last continuous blank of A and C. `alone` requires both B marks together in that suffix, with `alone_sign` and a count of all such steps. `first`, `loss`, `back`, `entries` and `last_exit` are the first entry, first blank after entry, first return to the original sign, entry count and latest exit. `hand,offset` are terminal B readings. `flow` and `geom` are signed integrals. `stretch` is a peak absolute transit change. `blank_bound` is the first successful whole-time check, `radius` the largest terminal radius. |
| [fall_trace](fall_trace.csv) | Every eighth of a time unit for selected releases. Lowercase head names are hands, `pa,pb,pc` offsets. `flow,geometry` are left minus right, `extension` is the sum of the two current transit changes and `rate` is local to the last section on the A side. |
| [profiles](profiles.csv) | Terminal state, one section per row. Road 0 is A, 1 is C. Section zero is at the outside end. `f` always points towards B. Stored heat is a density. |
| [shape](shape.csv) | One release through 16, seven travel laws. For the two arrivals $a_n$ from A and C, `change` is $h\sum\lVert\Delta a_n\rVert^2$, `energy_in` is $4h\sum\lVert a_n\rVert^2$ and `roughness` is their quotient. `peak_input` is the largest absolute incident component. `stretch` and `profile` are peak absolute A-side extension and compression estimate at its tip. |
| [ripple](ripple.csv) | Matched immediate and delayed arrivals in $3\leq t<5$. `left,right` are the current changes of transit. `tip` is the A-side compression estimate nearest B. |
| [hold](hold.csv) | One or both arms relax. `denom` is the inverse cold rate, with zero for the ideal control. `soft` is the acceleration coefficient. `start` is the step at 32. `e32,i32,y32,p32` describe that checkpoint. `reach,rate` are $D,R$ in the [bound](BOUND.md). `grant` is a further duration, −1 for no certificate and 4,294,967,294 for the ideal search ceiling. Bounds use duration zero if there is no certificate. `centre,ends,floor` and the next-unit values test the inequalities. `broken` is the first failure at or after 32. `ratio` is the largest squared change divided by the allowed budget at whole-unit checks with a small allowance. |

## Heat and load

| Table | What a row means |
|---|---|
| [touch](touch.csv) | Initial screen at mesh 2. `root,tip` are A-side heat densities just after preparation for the read. `hand,offset` are the largest positive excursions, `max_hand,max_offset` capture either sign. `cost` is the impulse work. `work` is net port work on B during the read. |
| [reach](reach.csv) | Eight units after a velocity increment. `start−exported+work=ready`. `heat,near` describe prepared road heat and mean density beside B. `mech0,radius0` refer to the untouched donor before the intervention. `negative` indicates a negative first offset entry. `work_b` is net work through the ports. `extension` is the larger peak transit change. |
| [reach_trace](reach_trace.csv) | Selected reads sampled at 128 per unit. `spring` is B's elastic coordinate, `force` its shear force, `drive` the net incident drive, `power` port work per unit time, `heat` the two paths’ heat increment that step and `work` cumulative B port work. |
| [joint](joint.csv) | At time 64 change which states can cooperate in an eight-unit read. `limit` is the cold cap, `peak` the maximum fraction used at B and `dry` the dissipated sliding work. `pre_` fields refer to the undisturbed donor. `before−exported+cost=after_kick`. The final force bound must be compared with `min_cap` before extrapolating. |
| [tune](tune.csv) | Uncapped in the measured interval. Velocity is `scale` divided by the square root of mass. `pre_force,peak` are maximum consumed cap fractions multiplied by 16. `peak_radius` is the largest final displacement bound across heads. |
| [stock](stock.csv) | A six-unit screening read with mass 8. `faster,weaker` are the two B sensitivities. `pre_peak,force` are peak equivalent cold caps before and after the push. `heat` describes the undisturbed paths. |
| [press](press.csv) | One 32-unit read of the loaded contact. `writer,reader` identify the two sensitivities on each side of the intervention. `same,reverse` change velocity by a fixed magnitude, `paid` fixes kinetic work. `pre_hot,pre_local` are the two paths’ heat and B heat. `previous−exported+work=ready=output+heat+pad+lost`. Here `output` is remaining mechanical energy. |
| [again](again.csv) | Seven records per preparation. `first` asks at 64, `wait` and `twice` ask at 128 without or with a previous read. In a transplant the path donor comes first and the contacts second. `stock` counts both donors when assembling a new chamber. `stock−exported=pre` and `pre+work=after+lost`. `hot,local` are the final path and B heat. `radius` and `force_bound` are evaluated 64 units after this push. |
| [margin](margin.csv) | First-slip experiment with A negative and B cold cap 64. `permille` scales the reference energy. `probe` gives the impulse work and `speed` its velocity increment. `pre_peak` and `threshold` are the maximum force corrected for thermal weakening during writing and probing respectively. `time` is the read duration in whole units. `after` is remaining mechanical energy. `tail` bounds the later effective force. |

## Complete wave records

[Release](release.csv) has every step of the two initial mild histories through 64. [Answer](answer.csv) has every step of the four continuations through 32 after the fixed velocity increment. The mesh is 2. `va,vb,vc` are new velocities. `hand,e,skin,body` are new B values. `ab,cb` are incident samples that drove that step. `force,limit,slip` are the solved B force, cap evaluated from old heat and actual signed slip.

| Branch | Preparation | Read | Matching `press` ID |
|---:|---|---|---:|
| 0 | Aligned | Before either continuation | — |
| 1 | Opposed | Before either continuation | — |
| 2 | From 0 | Mild | 257 |
| 3 | From 0 | Strong | 266 |
| 4 | From 1 | Mild | 293 |
| 5 | From 1 | Strong | 302 |

[Carpet](carpet.csv) adds group indices 0–23 on each arm. Each row averages eight consecutive sections. `heat` is density, `strain` the signed sum divided by reference length, `energy` the mechanical energy density and `response` the compression estimate. Step zero is included. Release records occur every 32 steps through 16 units and every 256 thereafter. Read records occur every eight steps through four units. The two histories are stored in experiment order, with their continuations next to each parent.

## Matched hands

[Sight](sight.csv) describes a [constructed pair](OBSERVER.md). `swell` is the right thermal length coefficient, `prefix` the matched count, `extra` the added wave cost and `start` the energy in each world. Gaps in $y,v,e$, heat and drive are maxima over the prefix. `skin_effect` compares thermal and fixed contact rates with fixed travel, `travel_effect` toggles travel in the packet world and `clean_gap` removes the packet from that world before comparing hands. `after` is the largest hand gap in the next unit. `first_split` requires a hand gap above $10^{-9}$. Local estimates are scored separately.

[Packet](packet.csv) and [hands](hands.csv) keep complete records for pairs 20 and 47. The two left-arm coefficients per section point towards B. Hand suffixes 0 and 1 denote the skin and length worlds. `h0,h1` are contact heat. `stretch` is the second world's right extension. `clean,fixed,plain` are B hand positions with no packet, with packet and fixed transit, and with neither packet nor travel change.
