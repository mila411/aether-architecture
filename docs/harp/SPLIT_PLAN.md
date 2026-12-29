# Can the lamp keep its own scale?

[Harp](README.md) · [Four histories](DUET.md) · [Calibration input](duet_light.csv)

The primary display did not single out the compression during the second drive in any of the 50 successful two-road comparisons. An early display selected on four histories at 64 changed its mind on other meshes. We have already seen the four source histories at 32, 64 and 128. Use all three for exploration. Keep these choices fixed for the other grids.

## Put the reference inside the lamp

Each absorbed plane leaves rotational energy after paying for axial recoil. Replace the pair of balanced rotors by **two** such pairs, each rotor of unit inertia. Call the nonnegative spin magnitudes $R,T$. Let $P$ be the axial momentum of the source and $I$ the current absorbed power as in the previous instrument. With absorbed energy $e$ compute

$$\delta=e-(P'^2-P^2)/16,\qquad P'=P+e/8.$$

A dark step does nothing. Initially $R=T=0$. On illumination put the entire $\delta$ into $T^2$ if $T>0$ or if $R\ge0.32$ and $I\le10^{-6}$. Otherwise put it into $R^2$. The second rotor's own motion holds the selection. The first coasts. There is no launch counter or timeout. The ideal clutch has no mass or cost. This is a deliberate remaining assumption. Only $R^2+T^2$ belongs in the energy account. A scalar instrument on the same input can check it. The division cannot change the force or the amount of light intercepted at this port.

## Freeze two readings

At the end of the second observed return, the old total spin at 32 exceeds that at 64 by about $12.3\times10^{-6}$. At the end of the third, the difference is about $36.6\times10^{-6}$ for the unmodified road. Try a slope of 3. Endings and packet numbers are laboratory concepts. The lamp only sees a faint input, once enough rotational motion is present.

On a single illuminated sample after taking the energy, require $T>0$ and $0<I\le10^{-6}$. Try

$$0.36798\le\lambda(\sqrt{R^2+T^2}-3R)+3(0.32355)<0.368016.$$

* **Compare** uses $\lambda=1$. The observed high edge of the first-only cases and low edge of the later-only cases at the three known grids lie on opposite sides of this band edge.
* **Level** uses $\lambda=\sqrt{0.25/D_*}$. Infer $D_*$ from the present state alone. The rotational sum plus $P^2/16-8P$ equals the original total cost $D+D^2/1024$ in this model. Take its positive inverse. This cancels a uniform change of amplitude. It need not cancel changes of recoil, contact or opening. Keep the clutch and power gate identical.

Test the four histories through 48 on all grids from 8 to 256 by eights. Check the two-drive precondition explicitly. Keep failures to isolate the second drive, implement the interventions or empty the road. Score a reading only when it occurs on `live` and `once` after a detectable difference from `bare`, with silence on `late` and `bare` through exhaustion. Repeat the six dose ratios and six tap ratios of [the earlier trial](duet.csv) on 32, 64 and 128. Also compare the narrow road. Neither date, a waiting interval nor any output of another instrument may enter the displays. The reference can be mis-set by a different light. A finite family of successes will not exclude that failure.
