# A limit on what can come back

[Construction 44](README.md) · [One update](MODEL.md) · [Ageing](age.csv) · [Matched twins](prior.csv)

## Proposition for this chamber

Fix one of the finite meshes, the three ordinary return springs, drag, positive contact and road relaxation, the lagged roads, connected heat exchange with $0<\lambda<1$, positive scattering and positive skin to backing conductance. Keep the contact materials fixed throughout each comparison. After the last finite input, consider the model in real arithmetic.

* With the vent closed and the full integration defect returned, all mechanical and lag components tend to zero. Both directional temperatures and every skin and backing temperature tend to one value, **total energy divided by 222**.
* Exporting the defect leaves the same conclusion with the **remaining** total energy. A positive vent conductance at each backing takes the chamber to the cold state.
* Thus two closed histories of the same energy have the same limiting state. Any common sequence of subsequent inputs from that state has identical responses. A read may produce fresh temperature differences and dry work. It cannot make that common state answer differently about the two histories.

This concerns a limit and exact common preparations. It does not make a finite, nearly uniform field exactly uniform or guarantee continuity of a binary verdict close to yield.

## 1 · Heat in a stationary apparatus

Write one entry per directional temperature and one per contact reservoir. In the absence of generation the closed thermal update is a fixed row-stochastic matrix $P$. Conduction at a head, scattering and partial streaming are positive averages. All retained fractions are positive. The graph links the two directions, both skins of each road and each backing. The centre skin is shared. Following edges over several steps reaches every entry from every other entry. Self loops allow paths to be padded to equal length.

Hence some power has every entry at least $\epsilon>0$. For $N$ entries that power contracts the range by at least the common fraction $N\epsilon$ (subtract the common minimum weight in each column). Capacity weights $c_i$ are a left invariant by the boundary heat balances. The common value is $\bar T=\sum c_i T_i/\sum c_i$. In particular every bounded, two-sided orbit of this closed map is already constant. Looking arbitrarily far back forces the present range to zero. With a vent, a positive part of every row eventually sees the cold exterior. The same argument with the cold datum held fixed contracts the absolute maximum.

For a closed system with no mechanical source the mean-square spread

$$
R^2=\frac{\sum_i c_i(T_i-\bar T)^2}{222}
$$

cannot grow, by convexity and the invariant weights. Each section contributes $2h[(T-\bar T)^2+j^2]$ to the numerator. A thermometer misses the second term. **The range of scalar temperatures can grow from zero while $R$ decreases.** A uniform scalar field with surviving currents is a prepared example in [flux.csv](flux.csv).

## 2 · Why there is no spare mechanical coordinate

The argument extends [Skein's fixed-transit case](../skein/BOUND.md#why-only-one-arm-needs-to-relax) to these two heated, lagged arms. All energies are nonnegative. Mechanical energy decreases by physical dissipation and the full integration defect even when heat is returned. Total input is finite. On a fixed mesh the state is bounded, including all internal delay components. Each lag is a contracting average of bounded incident differences.

Drag makes each squared velocity summable. At a head, creep produces $4hr e'^2$ with rate bounded below. At a road section with incident difference $s$ and $x=h$ times its mobility the heat density increment is $2Zx s^2/(1+x)^2$. Its coefficient also has a positive lower bound on this mesh. Thus velocities, elastic shear and section input differences all tend to zero.

Consider any limit point and a convergent subsequence of translated windows of steps through it. Compactness and continuity of the update, including the continuous yield law, give a bounded orbit through that point extending arbitrarily far in both directions. On this orbit all velocities, shear and section input differences are exactly zero at every step. No dissipation, backing return or lag source remains. Consequently all lags vanish and the thermal part is a bounded two-sided orbit of the source-free map above. The transit coefficient is constant on each section.

At the outside port A the returning wave must be constant, since the fixed spring balances $2Z$ times that arrival. A sends its negative back to the road. Both inputs at the adjoining section agree. Each direction has the same constant input $u$ to a delay stage of the form

$$
o'=a u+b z,\qquad z'=b u-a z,\qquad b^2=1-a^2,\quad |a|<1.
$$

The only bounded two-sided internal state is $z=bu/(1+a)$ and the output is $u$. The first section therefore returns the negative of the required arrival. That arrival must vanish. Repeating along this finite arm forces all its fields to zero. Repeat from C. With both incident fields zero the spring at B must also be unloaded. Every limit point now has zero mechanical and lag state.

The total energy has a limit by conservation or monotone loss to the exterior. The preceding argument fixes the one possible limit point at that energy. Compactness then gives convergence. The proof neither estimates a continuum decay rate nor requires that the fields reach their limit on a finite tick.

## 3 · Reading costs and the scope of erasure

The exact equilibrium experiment explicitly removes residual waves, spring displacements, contact motion, shear and lag, sets $j=0$, and assigns the uniform temperature of the stated budget. Removing all motion exports energy. Replacing heat can require a compensating input. These are laboratory preparations. No such operation occurs in [the untouched runs](age.csv). The chamber has no heater that watches for convergence.

Equality includes both directions, internal delay states, the lag, all contact coordinates and material parameters. Every transition and every identical paid input preserves this equality by substitution. This applies also to a deterministic observer that can condition its next input only on its own identical record. An external log, a history-dependent choice of timing, unequal totals or a new material can supply information outside the proposition.

The fixed-point claim fails for thermally isolated sections. A nonrelaxing spring, a permanent rest length, independent work store, field fluctuations or heat converted into force would require another argument. The positive rates here guarantee neither a universal arrow of time nor a result about natural light.

## 4 · A finite bound the laboratory can actually use

After any checkpoint with remaining mechanical energy $M$, Cauchy–Schwarz bounds both the hand and offset by $\sqrt{2M(1/k+1/K)}$ for return and shear stiffnesses $k,K$. The contact force can cost at most $\sqrt{2KM}$ in magnitude. Since $\phi\le1$, the cold cap which that force could reach is bounded by $(1+w)\sqrt{2KM}$. Code pads $M$ by $10^{-10}(1+M)$ as a numerical guard. This is not a certified rounding bound.

An offset and hand bound below 1 rules out either old mechanical mark without further work. A force bound below the chosen cap excludes a hidden later slip on the unforced continuation. Heat changes dissipation and propagation but cannot increase $M$. These statements leave room for an arbitrarily small residual motion and for a new paid test to disclose a difference.
