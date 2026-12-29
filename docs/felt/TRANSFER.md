# What gets written when a hand falls?

[Notebook](README.md) · [Cut the return](index.html#retreat) · [Compare two worlds](index.html#fork) · [Equations](MECHANISM.md)

On `shed` the second hand can support at most 0.2125 marks at rest. We chose a material on which a full mark must disappear if the system settles. The question is where its motion goes on the way down.

## A departure with no incident wave

Use the single bare strike, four mechanical steps per section and no extra packet. Times below are ticks from contact. The primary carries a wave from A to B in 672 ticks. The first emission occurs on tick 1. The branch needs another 2048 ticks in each direction.

| Tick | Observation |
|---:|---|
| 75 | Last motion at A. Its hand keeps 6.79197 marks. |
| 673 | First incident primary sample at B. |
| 679 | B's shoe sends the first nonzero sample towards C. |
| 693 | B reaches the positive mark. |
| 747 | Last primary input before the first blank at B. |
| 750 | B peaks at 4.01721 marks. |
| 751–891 | B moves back on every step. Both incoming ports at B are exactly quiet throughout. The shoe sends 105 positive and 36 negative samples. |
| 891 | First blank at B. Both B and the branch still carry motion. |
| 2727 | First sample reaches C. |
| 2799 | First possible influence at C of removing the retreat. Both the incident wave and C's motion first differ here. |
| 2834 | C first clears the positive mark on the intact run. |
| 2939 | A sample sent at B's first blank can first reach C. |
| 4847 | The altered C can first influence B. The difference at B first appears here. |
| 13312 | The ordinary run has a static certificate. B is at 0.12201 marks. C holds 1.17589. |

The falling hand releases stored motion through the spring between the hand and the brake shoe. We count the interval $(750,891]$ from the intact run. The laboratory determines these two dates afterwards. It neither commands the fall nor tests for silence inside the mechanism. [Every departing and arriving sample on the first flight](retreat.csv)

### At B during the fall

| Quantity | Energy |
|---|---:|
| Mechanical decrease of the pair | $1.0750915\times10^{-8}$ |
| Dry friction | $4.4974779\times10^{-10}$ |
| Slip loss | $5.1081843\times10^{-9}$ |
| Numerical debit | $8.4798666\times10^{-11}$ |
| Wave sent to A | $3.9163300\times10^{-9}$ |
| Wave sent to C | $1.1918543\times10^{-9}$ |

The last five quantities sum to the first within $3\times10^{-23}$ before rounding at this resolution. C is driven by the moving shoe. Heat never returns to a line. The corresponding [seven meshes](release.csv) keep the absence of incident waves and the full monotone retreat. At 128 steps per section the energy sent to C is $1.24132\times10^{-9}$.

### Did the shoe already have enough?

Consider a copy that sends **only** those 141 samples to a resting C. Let $W$ be the energy of that outward wave. On B's branch port $a=0$ and $b=v/2$. Sending $W$ also dissipates $W$ in the matched contact. At C the work rate on its hand is

$$
Z(av-v^2/2)=Z[a^2-(a-v)^2]/2 \le Za^2/2 .
$$

At most $W/2$ can reach C mechanically. Reaching $\theta=10^{-5}$ from rest costs at least $f_0\theta$ in dry work on C's hand plus $k_{\rm eff}\theta^2/2$ in potential energy. Even the best case therefore requires a supply at the shoe of

$$
2W\ \ge\ 4(f_0\theta + k_{\rm eff}\theta^2/2)
=1.2291667\times10^{-9}.
$$

At the peak, the kinetic and support spring energies of the shoe together are only $6.11207\times10^{-10}$. The link spring does $2.14523\times10^{-9}$ of net work on the shoe over the retreat. That includes release of strain already in the link. The actual cost $2W$ at the shoe is $2.38371\times10^{-9}$. The initial motion of the shoe alone is insufficient. This bound applies to the isolated experiment starting with C at rest. The ordinary C has already received earlier motion.

## A cut with an energy bill

Hold the mechanical load unchanged. Intercept only the branch component leaving B. Record the energy and impulse taken by the external fixture. In each row the original window stays fixed even if the changed return eventually alters B. Except in `strict` and `mute`, **every sample after 2048 passes**.

| Copy | Outgoing motion allowed during ticks 1–2048 | First C mark | C at end, in marks |
|---|---|---:|---:|
| main | All | 2834 | 1.17589 |
| omit | All except 751–891 | — | 0.06810 |
| keep | 751–891 | 2870 | 1.35246 |
| before | Through 750 | — | 0.46261 |
| after | After 891 | — | −0.37867 |
| flip | All with the polarity of 751–891 inverted | 3086 | −1.38871 |
| strict | 751–891 alone, then closed forever | 2870 | 1.06128 |
| mute | Closed forever | — | 0 |

Removing the retreat leaves the maximum at C at 0.41391. A reversed launch reverses all displacements. Flipping only the retreat has a different result from reversing the whole launch. [All marks](marks.csv) · [Cost and certificate dates](budgets.csv)

Every ordinary row above and every finite interception settles. On the permanently closed copies the **entire apparatus lacks a static certificate**. In `strict` the two velocities at B are still approximately $-4.95\times10^{-20}$ and $-3.92\times10^{-20}$ at the horizon. We keep the values. C's final velocities are exactly zero and the loads are supported. The last admitted wave has passed and no later input to C is possible under this filter. Only C gets the local claim.

## How early could it have happened?

For each cutoff $k=750,\ldots,891$, admit only one of the three intervals $(0,k]$, $(750,k]$ or $(k,891]$. Block everything else permanently. An [independent reader](../../tools/felt/timing.rs) checks all 426 outcomes by integrating a single mass at C and checking the static friction requirement of its shoe throughout. It uses the recorded wave and no contact solver from the crate.

* The earliest leading portion to leave a lasting local C mark with all the approach admitted ends on **785**. B still shows 3.30259 marks. C clears on 2835.
* With only the retreat available, the earliest such portion ends on **821**. B still shows 2.15404. C holds 1.00181. Shorten it by a single sample and the mark is gone.
* A suffix can also clear briefly and fail to hold. Pass 755–891 alone. C first reads at 2884 and goes blank at 2938. It finishes at 0.99643.

The earliest sufficient prefix depends on step size. The exhaustive one-tick search is for the four-step mesh. [Cutoff table](prefix.csv)

An ordinary first reading at 2834 can involve nothing sent later than 786. A reading at 2870 in the isolated copy can involve nothing sent later than 822. In each case B was still legible when that motion left. We have isolated a cause in the **process** of losing a mark. A notification of completed loss could not yet have arrived.

## A receipt for an event that might never happen

The `fork` material can retain a full mark at B. Make two otherwise identical worlds. Put a negative packet of width 24 sections and gap 240 on the initial branch in the second. Its unloaded force is 7/8 of B's shoe limit. The packet alone moves no mass. It costs $5.7421875\times10^{-11}$.

| Tick | No packet | Packet |
|---:|---|---|
| 693 | B reads | B reads |
| 961 | B's shoe and its output begin to differ between worlds | First packet sample at B |
| 1171 | B remains legible | B goes blank |
| 2838 | C reads | Same reading and same full local state at C |
| 3009 | C's local motion starts to differ | First different incident sample at C |
| By 13312 | B holds 1.02262 and C holds 1.39137 | B holds 0.96570 and C holds 1.19173 |

Before tick 3009 every incoming sample and every local position and velocity at C coincide. The sampled hand positions subsequently differ by up to 0.21276 marks. Reduce the reading to negative, blank or positive. The sequences agree on **every** tick through the later certificate, hence also afterwards in this unforced model. The same distinction survives all seven step sizes. At 128 steps per section B holds 1.01718 or 0.95892.

The search intentionally put the disturbance too late to change the first C reading. The equality of the later three-sign record and the eventual fate of B were measured. The [earlier choice](fork_search.csv) with B friction limits $(6,4)\times10^{-5}$ instead of $(6.25,4)\times10^{-5}$ still looked legible on 3328. B subsequently went blank on 9290 even in the undisturbed world. A short observation would have assigned the wrong fate.

In the perturbed fork, removing the retreat prevents the C reading. Keeping just the retreat gives a transient mark and then a blank on 3039. The sufficiency of the isolated wave for a lasting record is material dependent. [Seven comparisons](fork.csv) · [Local traces](fork_trace.csv) · [Counterfactual copies](fork_checks.csv)
