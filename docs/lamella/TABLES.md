# Reading the archive

[Lamella](README.md) · [Regeneration](CHECKS.md) · [Classifications](../../research/aether-lamella/src/bench.rs)

There are 22,748 data rows in 20 files. Ten files share the [screen format](../../research/aether-lamella/examples/book/screen.rs) and contain 11,033 paired runs, with overlap. Every run has two copies of the apparatus. In `fixed` only the differential motion of the remote pair is locked. The supports still move. All times in the files are **step numbers**, except `duration` in time units. A time unit contains $64q$ steps. Zero dates mean absent through the end.

| Writer | Files and data rows |
|---|---|
| [atlas](../../research/aether-lamella/examples/lamella_atlas.rs) | [face](face.csv) 1,920 · [bond](bond.csv) 1,920 |
| [yield](../../research/aether-lamella/examples/lamella_yield.rs) | [strength](strength.csv) 1,728 · [shoes](shoes.csv) 1,728 |
| [window](../../research/aether-lamella/examples/lamella_window.rs) | [window](window.csv) 483 |
| [skin](../../research/aether-lamella/examples/lamella_skin.rs) | [firm](firm.csv) 238 · [soft](soft.csv) 1,920 |
| [trials](../../research/aether-lamella/examples/lamella_trials.rs) | [trials](trials.csv) 686 · [events](events.csv) 686 · [costs](costs.csv) 1,372 |
| [after](../../research/aether-lamella/examples/lamella_after.rs) | [after](after.csv) 54 · [changes](changes.csv) 54 · [bounds](bounds.csv) 108 |
| [shear](../../research/aether-lamella/examples/lamella_shear.rs) | [shear](shear.csv) 356 · [transition](transition.csv) 356 · [energy](energy.csv) 712 |
| [mirror](../../research/aether-lamella/examples/lamella_mirror.rs) | [mirror](mirror.csv) 140 |
| [passage](../../research/aether-lamella/examples/lamella_passage.rs) | [live](live.csv) 2,381 · [fixed](fixed.csv) 2,381 · [series](series.csv) 3,525 |

## Screen rows

Use `id` only within one file or its companion tables. The first seven files in the list above, plus `trials`, `after` and `shear`, share these fields.

* `q until row` give resolution, last step and the earlier [level-road material](../stylus/level.csv). `share bond viscosity shear strength` give the mass fraction, D–S stiffness and damping, S–P tangential stiffness and multiplier of the S yield force. `compliance up` give the reciprocal stiffness of the combined hand and each upstream shoe. Zero retains that shoe's ideal dry constraint. S is always compliant.
* `tap z length` give the driven separation, arm impedance and the first arm length in units of $1/64$. All three lengths match unless a companion row says otherwise. `mu k drag pad limit` give receiver reduced mass, spring, damping, pad stiffness and yield force divided by $\theta$.
* `live0`, `live1`, `fixed0`, `fixed1` each have `first loss back entries` for the hand mark. Entries count every transition into either nonzero band. A return requires a previous loss and the first sign. `x` is final signed hand position. `early` and `later` are maxima of absolute hand position before $N=1704q+1$ and from $N$ inclusive. Positions use marks. `last` gives last input slip before $N$ and `yield` the first from $N$ onward.
* `wave stretch core front` date the first difference between the two live support inputs, elastic surface displacements, core displacements and distant inputs. `paid receipt reply` give first positive work, first pad slip and first departure from the locked swap at the far end. `reaction hand` compare copies, dating the first changed arm return and first changed hand position at either of the two observed stations. `slip` is the first live S slip of either station from $N$.
* `peak_e` is the largest absolute difference of elastic stretches from $N$ up to, and excluding, `slip`. `reserve` is the smallest remaining input force capacity from $N$ through the first write. It uses the whole remainder if there is no write. An earlier write leaves the capacity initialised at the cap. Use it only with the chronology checks. `early_set` is the peak absolute receiver offset over the same window as `peak_e`. `peak_set end_set` are the full absolute peak and signed final value. These columns divide displacement or force by $\theta$.
* `work heat dE dP` are raw net receiver work, plastic heat in its pad, global energy residual including losses, and global momentum residual. `read fresh prevent induce` are Boolean tests defined in [Search](SEARCH.md) and [Reaction](REACTION.md). The last two concern the whole run up to `until`, independently of whether the receiver pad ever slipped.

## Three joined experiments

Join `trials / events / costs`, `after / changes / bounds` or `shear / transition / energy` by `id`. The third file in each triplet has two rows per ID keyed by `load`.

The [event rows](../../research/aether-lamella/examples/book/record.rs) give `case mode past duration length1 length2 reverse`. `out` is the first unequal local departure. `changed` is the first cross-copy difference of a full C state, `apart` the first between the two live hand positions. `d_band` counts unequal live detector bands. `d_peak` is the peak core difference over the run and `f_peak` the peak traction difference before renewed slip, scaled by $\theta$. `start end distance` under each live prefix are first and last S slip and total absolute plastic travel in marks.

`first_set signed_peak peak_tick last_write flips last_flip` refer to the actual pad offset. A flip counts a change between nonzero signs at writes. `cost_at_write` is cumulative net work up to and including the first write. `work_before` is signed net work from $N$ before input slip. Both are raw. Each `sign` is the hand's first sign.

In the [ledger](../../research/aether-lamella/src/bench.rs), `initial final` include every store and line. Losses are `road skin viscous port inertia projection pad damper integration` in the order of the two local energy identities. `road` includes upstream plastic heat and the C hand, `skin` the S contact. `arms receiver` are final stored energies already in `final`. `sent paid` are internal net transfers. `p0 p1` give total momenta. `line_error load_error local_error impulse_error` compare the two internal accounts and the largest local residuals. These quantities use raw units. `speed remaining` are the comparison velocity and shifted energy. `dx0 dx1 ds` are future bounds in marks. `held retained` are the two [strict tests](BOUND.md).

## Step records

* [Live](live.csv) and [fixed](fixed.csv) contain every step from $N-6q$ through $N+48q$ for the five demonstrations. The CLI trace has the same columns after `case,q`. Units are raw. At C, `x d s` are stretches against P, `vx vd vs vp` are velocities and `ex es` are elastic displacements. `f a` are incident support and arm components and `g b` the outgoing pair of components. `fx fs` are signed shoe forces, `px ps` signed plastic **increments** and `jaw` the signed stop impulse. At the receiver `u0 u1 r0 r1` are incoming and returning waves, `y v e` the relative motion and elastic displacement and `plastic` the plastic increment. The four work and loss columns are per step.
* [Series](series.csv) samples the same five cases every 1/32 unit from time 10 to 32 inclusive. Positions and offsets are in marks. `p0 p1` are current S offsets. `set` is current receiver offset. `work` is cumulative raw net work. A short crossing can lie between samples. Use the dense traces to count it.
* [Mirror](mirror.csv) has a row per case, mesh and [intervention](MIRROR.md). `inputs difference state cost hands` count unequal updates. `first` dates the first unequal receiver state. `gap` is the largest absolute difference in receiver offsets in marks. Prefixes `a b` denote the two worlds, with hand dates and signs and peak absolute pad offsets.
