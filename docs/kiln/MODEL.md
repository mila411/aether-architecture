# What moves when the hand stops?

[Construction 44](README.md) · [Question](PROTOCOL.md) · [Limit argument](LIMIT.md) · [Transport](../../research/aether-kiln/src/thermal.rs) · [Laboratory](../../research/aether-kiln/src/lab.rs)

## Three different claims

[Fourier, chapter I (1822)](https://fr.wikisource.org/wiki/Th%C3%A9orie_analytique_de_la_chaleur/Chapitre_1) supplies the question of how adjoining pieces of a body exchange heat. The two-velocity description takes inspiration from the [Goldstein–Taylor model discussed by Arnold, Einav, Signorello and Wöhrer](https://arxiv.org/abs/2007.11792). Here even waste motion has to cross the finite apparatus. The contact law, transport step, boundary capacities and coupling to optical travel are choices in this experiment. The argument for this finite network is given [separately](LIMIT.md). Neither source describes a historical luminiferous aether with this constitutive law.

All quantities use [Skein's chamber units](../skein/MECHANISM.md). Temperature measures excess energy per reference capacity above a common cold datum. The heat carriers have a direction and an energy budget. They carry no phase, identity, momentum account or ability to perform work on an idle spring. A dissipative mechanical model coupled to these carriers is a limited hypothesis about the medium.

## One step

The three moving pairs A, B, C have relative coordinates $y,v,e$ for displacement, speed and elastic shear. The offset is $y-e$. Initially each outside sign $s$ sets $(4s,0,-s)$, with cost $10s^2$. B starts blank. Each arm spans 3 reference units with $96q$ sections. Time step $h=1/(64q)$, width $d=2h$, impedance 2. Indices on **both** arms increase towards B.

1. Run the unmodified [Skein mechanical step](../../research/aether-skein/src/lib.rs). Each contact uses its old skin temperature $T_s$ and $\phi=T_s/(1+T_s)$. Creep relaxes at $(1+f\phi)/2$ and the yield force is $Y_0/(1+w\phi)$. Both ends use $f=15,w=3,Y_0=16$. B has reduced mass 8, the ends 1. Return spring 1, shear stiffness 4 and drag 1/2 are common. Keep the [lagged road](../../research/aether-skein/src/path.rs) with mobility $(1+15T/(1+T))/16$, swelling $1/4$, compliance $1/8$ and lag $1/4$. The coefficient of the delay filter changes, while the mesh stays fixed.
2. Creep and slip warm the skin, drag the backing. The original contact exchanges heat $g(T_s-T_b)/(1+g(1/8+1/64))$ from skin to backing with $g=h$, using the freshly heated values. Section relaxation adds energy density to its own two populations equally. No new heat changes a force already solved in this tick.
3. Scatter and stream on both roads using the new skins. Then account for the numerical defect at each backing. If the outside vent conductance is $G$, remove the fraction $hG/(64+hG)$ of each resulting backing energy. The exterior has zero excess temperature. The device never measures this loss.

### Two populations per section

A road's thermal capacity per unit length is 1. A section has directional temperatures $u^+=T+j$ towards B and $u^-=T-j$ towards the end. Each has capacity $h$. Its energy is $2hT$. The extra coordinate $j$ measures existing directional bias. A freshly generated amount of heat changes $T$ alone.

First damp the bias by $\rho=(1+rh)^{-1}$. Put $p_i=T_i+\rho j_i$, $m_i=T_i-\rho j_i$. Move fraction $\lambda$ of each population by one section.

$$
u_i^{+\prime}=(1-\lambda)p_i+\lambda p_{i-1},
\qquad
u_i^{-\prime}=(1-\lambda)m_i+\lambda m_{i+1}.
$$

Recover $T'$ and $j'$ by half the sum and half the difference. A missing neighbour supplies the adjoining skin temperature. The outer skin receives $h\lambda(m_0-T_s)$ and the B skin receives $h\lambda(p_{N-1}-T_s)$ from that arm. **Both** inner terms use the same prior B temperature. Transport affects materials at the following mechanical step. There is no direct A to C term. The normal setting has $\lambda=1/2,r=1,G=0$. The differing mechanical and thermal delays are explicit assumptions.

* The fastest edge advances one cell per tick, speed 2. Mean speed between changes of direction is $2\lambda$. Neither is an assertion about a speed of light in nature. A positive temperature at A with all else cold first affects the B skin on tick $N+1$ and C on $2N+2$. The first positive value can be too small for a thermometer.
* The total of all heat capacities is $3(8+64)+2(3)=222$. The centre is a reservoir with two ports, never a fourth arm. The head fields store energies and road fields store densities. Summing their raw numbers gives the wrong equilibrium.
* Transport is a convex update for the directional temperatures and the skins since the outgoing weight at each skin is at most $2h\lambda/8$. In real arithmetic it preserves $T\ge|j|$ and all nonnegative energies. Dissipation supplies the new heat. With the vent shut, scattering and transport conserve it exactly.

## An independent length scale

For a unit, directionally balanced pulse far from a boundary, imagine a sign $S_i$ at step $i$ with correlation $\rho^k$ across $k$ steps. The step moves by $dS_i$ with weight $\lambda$, otherwise zero. This is a way to derive the variance of the linear map. No random source is used in Rust.

$$
\operatorname{Var} X_n=d^2\left(n\lambda+
2\lambda^2\sum_{k=1}^{n-1}(n-k)\rho^k\right).
$$

[Packet records](packet.csv) stop before even the fastest contribution can reach a skin. The [checker](../../tools/check_kiln.rs) computes the sum directly. For fixed elapsed $t=nh$ and $r>0$ the refinement limit is $2(2\lambda)^2[rt-1+\exp(-rt)]/r^2$. Its early behaviour is quadratic, its late slope gives diffusivity $(2\lambda)^2/r$. At finite spacing the random walk includes the step-size contribution to the variance. With zero scattering the limiting variance is $(2\lambda t)^2$. The finite chamber reaches a boundary well before the long-time free-space limit.

## Which energy is conserved?

Let $D_i=[m_i(\Delta v_i)^2+4(\Delta e_i)^2]/2$ be the mechanical integration defect of contact $i$. It is recorded even if its energy is returned. The reference closed experiment deposits $D_i$ in **that contact's own backing**. This is a numerical closure. The export control discards it as in Skein. The disconnected comparison has $\lambda=0$ and exports the defect too. The vented comparison uses $G=1/2$ and returns the defect.

The sum of motion (including all elastic energy and both delay states), skin heat, backing heat and integrated path heat changes by supplied work minus vent losses and unreturned defects. With motion alone the loss equals all newly generated physical heat plus the full defect. The [local receipts](books.csv) check each of the eight reservoirs separately. The defect is never counted as dissipation twice. Returning it does affect the later temperature. The two treatments and refinement expose this sensitivity.

A probe has a specified final direction $\sigma$ and kinetic cost $W$. The bench chooses the increment so that $v'_B=\sigma\sqrt{v_B^2+2W/m_B}$. Charge $m_B\Delta v(v_B+\Delta v/2)$ even when the contact is moving. This requires access to the old velocity. A slide is a nonzero increment in the dry part of the same mechanical solve. Its work $Y|\delta_s|$ heats the skin. The contact stores neither that sum nor the time of first slip. An exact force, a continuously resolved trajectory, a temperature or a date of slip are all additional laboratory observations.
