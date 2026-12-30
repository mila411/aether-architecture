# The cost of one more coordinate

[Stylus](README.md) · [Rust joint](../../research/aether-stylus/src/lib.rs) · [Dry solver](../../research/aether-stylus/src/solve.rs) · [Independent reconstruction](../../tools/stylus/motion.rs)

## A physical comparison

Start from Trestle's H and R on a foot of mass $M_P$. Split off $m$ for D. Give both parts the old foot speed. Their total mass, kinetic energy and momentum are unchanged. Set $x=H-P$, $y=R-P$, $d=D-P$, $s=(x,y,d)$. Velocities have order H,R,D,P. A point on a rigid lever has weights $a,1-a$. The sensing coordinate and its stored energy are

$$
u=ax+(1-a)y-d-o,\qquad
e(u)=u-\operatorname{clamp}(u,-c,c),\qquad V(u)=K e(u)^2/2 .
$$

$a=1$ touches the hand, $0$ the ruler and $1/2$ their midpoint. The last uses an ideal massless equal-arm lever. The offset $o$ and play $c$ are material choices. A tap can pull on one side and push on the other. In the slack interval its force vanishes. The three reaction weights $n=(a,1-a,-1)$ sum to zero. The foot feels the reader through its mounting and, when wired, through the terminal.

The rest of the elastic energy is

$$
U(s)=\tfrac12[k_H x^2+k_R y^2+k_D d^2+k_L(x-y)^2].
$$

Each mass can stick to P or slide with dry resistance $F_i$ in either direction. The foot is finite and free. A stationary common translation is immaterial to isolated relative motion. In the optical apparatus the travelling components share the momentum budget.

## One step

The rate is $64q$, with $q=2,4,8,16,32,64,128$. Unless labelled otherwise $q=4$. For step $h$ use the three **new** relative velocities $w_i=v_i'-v_P'$ and $s'=s+h w$. The ordinary spring force uses the midpoint of its two extensions. The stop impulse is

$$
J=h\frac{V(u')-V(u)}{u'-u},
\qquad J=h K e(u)\quad\text{at }u'=u.
$$

The sign convention gives impulse $-aJ$ to H and $+J$ to D. This pays the exact potential change even on a step crossing clearance. A touch in the data is a nonzero net impulse starting outside an existing compression episode. Opposite compressions of equal energy can give zero net impulse in one discrete step. The tables count resolved episodes only.

For dry impulse $b_i$ use $b_i=hF_i\operatorname{sign}(w_i)$ in slip and $|b_i|\le hF_i$ at stick. Internal impulses on H, R, D are $-h\nabla U((s+s')/2)-Jn-b$. The opposite of the ordinary and dry sum goes to P. Add any port impulses and solve all four momentum equations together. Bodies never take turns colliding.

At a single travelling port with impedance $Z$ and incoming component $A$, the matched outgoing component is $B=v'/2$. Impulse is $hZ(A-B)$, travelling energy received is $hZ(A^2-B^2)$ and the interface heats by $hZ(A-B)^2$. The optional [two-strand transmitter](TRANSMISSION.md) acts on D and P with opposite impulses.

## Why the solution is single valued

Eliminate the common velocity. For single ports let $d_i^*=m_i+h Z_i/2$ for all four masses and take the first three entries as $r$. The reduced inertia is $\operatorname{diag}(r)-rr^\top/\sum_i d_i^*$. It is positive definite since the remaining foot has positive mass. Add $h^2\nabla^2 U/2$ and any nonnegative terminal resistance. The resulting matrix $A$ defines a strictly convex quadratic in $w$. For a fixed $J$ the dry term adds $h\sum F_i|w_i|$. Checking the admissible sticking and sliding faces gives its unique minimum. The construction checks impulse balance after solving.

On a single compressed branch the stop adds $h^2Knn^\top/2$. At a crossing use the dry solution with load shifted by $-Jn$. Subtracting the two optimality conditions for different impulses shows that $n^\top w$ cannot increase with $J$. The secant slope of a convex potential cannot decrease with its second argument. Consequently the required impulse minus the trial impulse decreases strictly. Zero and the impulse evaluated on a free step bracket the root. Bisection stops at equality, adjacent representable endpoints or 64 iterations.

## What the ledger charges

Multiply each momentum equation by the corresponding new velocity and sum. The local equation is

$$
\Delta(T+U+V)+\sum_i b_i w_i + Q_{\rm slip}
 + \tfrac12\sum_i m_i(v'_i-v_i)^2 = E_{\rm in}-E_{\rm out}.
$$

The last sum is the integration loss. It can change a borderline observation. It is kept apart from dry and port heat. This model tracks the cost of heat without feeding it back into the springs. The two moving branches each store $hZ A^2$ of energy and $hZ A$ of signed impulse per cell. In closed runs they are included at both ends of the ledger. A collector on a control copy is charged the actual diverted energy and momentum.

A displacement mark is a diagnostic of this apparatus. Reading $d$ on the bench is still an external operation. The paired line tests whether the motion has a consequence without anyone testing its sign. Absolute position, a permanent log, a detector of friction force, and a physical cost for the laboratory's final inspection remain outside the apparatus.
