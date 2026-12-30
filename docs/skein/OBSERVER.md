# One trajectory, two moving causes

[Skein](README.md) · [Watch the hand](index.html#sight) · [Construction](../../research/aether-skein/src/sight.rs) · [All 108 pairs](sight.csv) · [Packet](packet.csv) · [Free motion](hands.csv)

A faster contact can change a hand. So can a longer path. We ask which explanations the hand can eliminate. This experiment uses a separate preparation from the two-ended press. It is a finite test of observability with an unknown incoming field.

## What the hand receives

Grant B the local sequences of position $y$ and speed $v$. To make the test demanding, also grant sample order, step duration and the bare masses and elastic constants. B gets no global state, absolute launch time, motion at A, unobserved incident wave, clock on the road or record from the other world. An experimenter can compare both chambers at every sample. The comparison itself does no work in the model.

Start with two three-unit arms. B has skin heat 2, speed $V$ and zero initial displacement. The right arm starts with heat density 1. The left arm has fixed rate $1/16$, fixed travel and no initial heat. The other contacts are cold.

| World | Contact at B | Right arm | Extra initial motion |
|---|---|---|---|
| S | Thermal acceleration | Fixed travel | A has an initial speed |
| L | Constant flow rate | Thermal travel change $\beta$ | A finite wave in the left arm |

Both B caps remain sensitive to heat. Neither contact slides during the matched window. Only the sub-yield rate sensitivity changes. Both right arms also have thermal acceleration of creep. The initial fractional transit change in L is $\beta/2$ because $H=C=1$. In the lengthening case $\beta=3/8$ the initial travel equivalent is 3.5625 instead of 3. A negative coefficient tests shortening. Zero controls for a contact difference in the absence of a travel difference.

The extra motion in S costs exactly the energy of the prepared packet in L. A's earliest departure takes three units to reach B. The comparison windows last at most three units. At this discretization the first port reception of a new departure occurs after the reference flight. Both worlds have the same total initial mechanical plus thermal energy. The unobserved motion is in different places.

## Solving for a finite past

Given the desired B velocity $v'$ in S, the constant-rate pad in L would need

$$
e'_L=(e_L+hv')/(1+h r_L).
$$

The port force difference required to execute the same motion follows by subtracting the two momentum equations. Calling the incident samples at B $ab,cb$, require

$$
(ab-cb)_L=(ab-cb)_S+K(e'_L-e'_S)/(2Z).
$$

During preparation only, advance a scratch chamber with this desired left arrival, using the actual right arrival, and allow both arms to hear the corresponding replies. Save the missing left arrival at each step. A one-way difference wave on the constant-rate left arm superposes linearly even while its discarded heat grows. Its thermal acceleration is disabled. No effect of a changed A departure can return during the chosen window.

In order of earliest access the initial slots are the outgoing and internal samples nearest B, then the next two, moving outward. For distance $j$ counted from zero, the pivot for either slot is $(1+hr_L)^{-j}$. Each crossed section contributes the factor $1/(1+hr_L)$. There is a first-arrival path with that product. More distant slots have no effect yet. The resulting triangular system has a nonzero diagonal on a finite grid. `packet` generates one row at a time by applying the transpose of a free propagation step. Forward substitution gives the initial amplitudes. The scratch calculation and desired record are then discarded. **Only an ordinary initial field enters the live chamber.**

This is an engineered ambiguity. It is an existence example in a family allowing that extra unknown wave. It gives no rate at which such matches arise spontaneously. It also does not claim that changing just one travel coefficient always mimics a softer pad.

## What agreed

In [case 47](sight.csv), $q=4$, $\beta=3/8$, $V=5.4375$ and a two-unit window give 512 matched updates. The extra field costs 3.3702651411 and each chamber starts with 23.1534682661.

| Measurement during the window | Maximum absolute difference |
|---|---:|
| Hand $y$ | $8.89\times10^{-16}$ or less |
| Speed $v$ | $2.23\times10^{-15}$ or less |
| Elastic part $e$ | 0.759007 |
| Local heat $S+U$ | 1.254669 |
| Net incident drive | 3.036027 |
| Remove the packet, compare the two hands | 0.674551 |
| Keep the packet, disable right-hand travel change in L | 0.016027 |
| Change only the contact in S, with no local packet | 0.674250 |

The last comparison uses a quiet A control. The distant A speed is causally irrelevant throughout this window. Both material interventions have a measurable effect. The peak offset is **1.229314 in S and 0.708759 in L**. A hand with almost the same entire trajectory can sit on a marked contact in one world and a blank one in the other. At step 513 the hand difference exceeds $10^{-9}$. During the following unit it reaches 0.241439. An observer given a longer record has new evidence.

For all combinations of $q=2,4,8,16$, $\beta=-3/8,0,3/8$, $V=5.4375,-5.4375,0.5$ and windows of 1, 2 and 3 units, both hand and velocity differences stay below $2\times10^{-14}$ on the prefix. All 108 pairs separate above $10^{-9}$ in position at the very next update. In all 72 nonzero-travel pairs, keeping the packet but fixing the travel changes hand motion by more than 0.0005. The 36 zero-travel controls give zero effect. Tiny numerical differences are reported as such. The finite linear preparation argument supplies the idealized match. The printed decimals alone would not prove exact equality.

The size of the initial push determines whether a disagreement inside the contact crosses a mark. For $|V|=5.4375$ all 72 pairs have a skin-world peak above 1.20 and a length-world peak below 0.77. For $V=0.5$ both peaks stay below 0.10 in all 36 pairs. These 72 strong preparations include the zero-travel controls. They are a different subset from the 72 with nonzero travel change. Removing the prepared wave exposes a hand difference above 0.02 in **every** pair.

## A second local instrument

Give B its own elastic coordinate at successive steps as well. In a step known to be below yield and with $e'\ne0$ it can infer

$$
r=(e+hv'-e')/(he').
$$

Even in sliding it can infer the net incident drive if the calibration and the current force are available,

$$
D=m(v'-v)/h+(Z+d_{\rm drag})v'+k(y+hv'/2)+K e'.
$$

Measured maximum rate error on $|e'|>10^{-3}$ is below $3\times10^{-13}$. Maximum force error is below $2\times10^{-12}$. The rate formula becomes ill-conditioned near zero and needs a separate slip test. The inferred force is a difference of two arrivals. Many paths can deliver the same difference. This additional channel separates the causes in the constructed pair without recovering absolute length. The work and response of a device measuring $e$ remain open.
