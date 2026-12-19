# Aether wind and the Michelson–Morley experiment

Give an [aether](MATERIALS.md) with density $\rho$ and shear modulus $G$ uniform motion through a laboratory. Fix the source, splitter, mirrors and detector in the laboratory during each measurement. How much of wind direction and speed can an internal observer infer after light traverses both arms and returns?

[An observer's clock and ruler](OBSERVER.md) moves the entire apparatus including the splitter and counts time using optical round trips alone. It compares which motions give records indistinguishable from rest when the observer cannot consult the external seconds and angles used here.

For light that raises its own wind, see [aether wind from communication](FLOW.md). It calibrates against uniform wind and compares downwind, upwind and partial drag on a moving grid.

## A first rotation

Run at the workspace root. All three examples use only the standard library and write CSV to standard output.

```sh
cargo run -q -p aether-optics --example michelson
cargo run -q -p aether-optics --example mm1887
cargo run -q --release -p aether-optics --example wind_pulse
```

- [michelson](../../research/aether-optics/examples/michelson.rs) computes outward and return paths and interference for both arms at 16 headings and again after one turn, 17 observations in all. One clock measures departure and both returns.
- [mm1887](../../research/aether-optics/examples/mm1887.rs) applies a common reduction to the published 1887 tables and synthetic data.
- [wind_pulse](../../research/aether-optics/examples/wind_pulse.rs) generates and reflects actual elastic waves along short arms. Its evolution has no access to the optical path formula.

```rust
use aether_optics::{ArmLaw, Material, Michelson, Photon, Wind};

fn main() -> Result<(), &'static str> {
    let medium = Material::new(1., 1.)?;
    let wind = Wind::new(1e-4, 0.)?;
    let mm = Michelson::new(medium, wind, 11., 550e-9, ArmLaw::Rigid)?;
    let mark = mm.observe(0.)?;
    let shift = mm.quarter_turn(0.)?;
    assert!(mark.a.outward.seconds < mark.a.inward.seconds);
    assert!((shift - 0.4).abs() < 1e-7);

    let packet = Photon::gaussian(1.)?;
    let p = packet.ports(&mark, 0.)?;
    let q = packet.ports(&mark, -0.25)?;
    assert!((p.phase_with(q).unwrap() - mark.fringes).abs() < 1e-12);
    println!("{shift} fringes, P(dark) = {}", p.dark);
    Ok(())
}
```

### Changing conditions

Positional arguments to `michelson` are `rho G w_x w_y arm_length_m reference_wavelength_nm [rigid|contracted [tone|marked|width_in_periods]]`. Velocity components are fractions of reference light speed $c_0$. The Rust API uses meters for wavelength and radians for angles. CSV angles are in degrees.

```sh
# 2.25 times the reference density
cargo run -q -p aether-optics --example michelson -- 2.25 1 1e-4 0 11 550
# Control changing only length in the direction of motion
cargo run -q -p aether-optics --example michelson -- 1 1 1e-4 0 11 550 contracted
# Mark the two paths to distinguish them
cargo run -q -p aether-optics --example michelson -- 1 1 1e-4 0 11 550 rigid marked
# Gaussian packet of width 0.1 periods, reporting time and detector per photon
cargo run -q -p aether-optics --example michelson -- --events 1 1 1e-4 0 11 550 rigid 0.1
# Read reflected waves in time order
cargo run -q --release -p aether-optics --example wind_pulse -- --trace
```

## How does light move in the original papers?

[Michelson in 1881](https://en.wikisource.org/wiki/The_Relative_Motion_of_the_Earth_and_the_Luminiferous_Ether) treats light as vibration of an all-pervading aether and neglects drag from air motion as small. [Michelson and Morley in 1887](https://en.wikisource.org/wiki/On_the_Relative_Motion_of_the_Earth_and_the_Luminiferous_Ether) split a beam, return it by mirrors and read the fringes after recombination. Including the delay along the transverse arm overlooked in 1881 halves the initial predicted shift. This implementation starts by computing travel time from rays and interference from wave phase.

The account supplies no rule for individual photon paths or detection events. [Einstein's light quantum proposal](https://personal.lse.ac.uk/robert49/teaching/ph232/pdf/einstein-lightquantum.pdf#page=1) dates to 1905. The single-photon measurements below add an experiment with modern detectors in an imagined 1887 world.

### Speed of matter and speed of aether

The [1886 paper on moving media](https://en.wikisource.org/wiki/Influence_of_Motion_of_the_Medium_on_the_Velocity_of_Light) presents Fresnel's argument. With exterior aether density one, excess density $\Delta$ inside the medium and $n^2=1+\Delta$, a fraction $1-1/n^2$ of the transparent body's speed adds to the speed of light. This corresponds to $G=1$ here.

`Wind` takes the **velocity of aether itself** already measured in laboratory coordinates. It applies no automatic drag factor to body speed. Density and modulus can vary independently. In particular, a first-order effect in body speed cannot determine the second-order effect measured here.

## Moving the medium

Use one cell as length unit and its reference light crossing time as time unit. Set $c_0=299\,792\,458$ m/s and $a=\sqrt{G/\rho}$. Wave speed relative to material is $a c_0$ and wind speed in the laboratory is $c_0\mathbf w$. With `Wind::new(1e-4, 0.)` the aether moves toward $+x$. The apparatus as seen from the medium travels toward $-x$.

[MovingPlane](../../research/aether-optics/src/wind.rs) stores material properties in material coordinates $\mathbf X=\mathbf x-\mathbf w t$. Transforming the previous stationary grid elastic wave equation to laboratory coordinates gives

$$
\rho(\mathbf X)(\partial_t+\mathbf w\cdot\nabla)^2 u
=\nabla\cdot(G(\mathbf X)\nabla u)+f(\mathbf x,t).
$$

This follows from translating a grid at constant velocity. For the analogous uniform case see [lecture notes on sound in moving media, equation 1.53](https://perso.ensta.fr/~cotte/files/Poly_MF208_2023.pdf#page=15). Our field is a single displacement normal to the plane.

The masses, springs and perimeter of `Plane` move together. Each step transforms only `LabForce` positions and `at` observation locations back to material coordinates. Use the same bilinear weights to distribute force and read oscillations. This avoids losses from repeatedly interpolating an entire waveform to a different grid. `Motion.velocity` gives material velocity half a step earlier. `material` gives properties of the nearest cell. Once the finite grid has passed, `at` returns `None`. Conservation checks use internal vibrational energy in the comoving frame.

```rust
use aether_optics::{Material, MovingPlane, Plane, Wind};

fn main() -> Result<(), &'static str> {
    let dense = Material::new(2.25, 1.)?;
    let plane = Plane::from_fn(45, 35, |x, _| {
        if x < 20 { Material::REFERENCE } else { dense }
    })?;
    let mut lab = MovingPlane::new(plane, Wind::new(0.25, 0.)?);
    assert_eq!(lab.at(22., 16.).unwrap().material, dense);
    for _ in 0..24 {
        lab.advance(&[])?;
    }
    assert_eq!(lab.offset(), [4., 0.]);
    assert_eq!(lab.at(22., 16.).unwrap().material, Material::REFERENCE);
    Ok(())
}
```

### Solving long paths through a uniform region

[Wind::flight](../../research/aether-optics/src/wind.rs) uses the wavefront in uniform material governed by the same wave equation. Laboratory frequency and wavenumber satisfy $\omega=c_0(\mathbf w\cdot\mathbf k+a|\mathbf k|)$. With wavefront normal $\hat{\mathbf k}$, group velocity is $c_0(\mathbf w+a\hat{\mathbf k})$. For displacement $\mathbf d$ in meters to a fixed point, the arrival time $t$ in seconds satisfies

$$
|\mathbf d-c_0\mathbf w t|=a c_0 t
$$

Take the positive solution. For $\mathbf e=\mathbf d/|\mathbf d|$, $\beta=|\mathbf w|/a$, $s=1-\beta^2$ and $p=\mathbf w\cdot\mathbf e/a$, speed toward the target relative to reference speed is $g=a(\sqrt{s+p^2}+p)$. Upwind, use $a s/(\sqrt{s+p^2}-p)$ to avoid cancellation. Restrict to $|\mathbf w|<a$ so a round trip is possible.

- `seconds` gives $|\mathbf d|/(c_0 g)$.
- `normal` gives $(g\mathbf e-\mathbf w)/a$. The wavefront normal tilts to offset crosswind.
- `phase_speed` is phase speed along the normal divided by $c_0$, giving $a+\mathbf w\cdot\hat{\mathbf k}$. For fixed source frequency this also equals wavelength ratio $\lambda/\lambda_0$.

At $a=1,\ \mathbf w=(0.6,0)$ a wave reaching a mirror directly above has normal $(-0.6,0.8)$, group velocity $(0,0.8)c_0$ and normal phase speed $0.64c_0$. [Tests](../../research/aether-optics/tests/wind.rs) check the three independently.

### Frequency at a moving material interface

Join regions of densities 1 and 2.25 with modulus 1 on both sides and move them together at $w_x=1/8$. In a [test with a fixed line source and two receivers](../../research/aether-optics/tests/wind.rs), emit for six periods. Record incident and reflected pulses on the near side and transmission beyond the interface. Estimate peak spectral power per packet from time differences of displacement at the detectors.

```sh
cargo test -p aether-optics --test wind a_moving_boundary -- --nocapture
```

Frequency is continuous in the frame moving with the interface. In the laboratory the preceding dispersion relation gives frequencies that depend on direction of travel. With $a_1=1$ and $a_2=2/3$ compare to the normal-incidence continuum solution.

| Wave | Frequency ratio to source | Continuum | Grid measurement |
| --- | --- | ---: | ---: |
| Incident | $1$ | 1.000000 | 0.999684 |
| Reflected | $(1-w_x/a_1)/(1+w_x/a_1)$ | 0.777778 | 0.778735 |
| Transmitted | $(1+w_x/a_2)/(1+w_x/a_1)$ | 1.055556 | 1.055808 |

Finite source width, packet width and grid dispersion shift the results slightly from ideal plane waves. The interferometer mirrors stay fixed in the laboratory. The reflecting surface moving in this test is a **material boundary** traveling with the aether.

## From time difference to fringe shift

[Michelson](../../research/aether-optics/src/michelson.rs) sets arm A at $\theta$ and B at $\theta+\pi/2$ and computes four flights from splitter to mirror and back. Assume the mirrors return light in the required directions with spatial overlap at recombination. For equal rigid arms with A parallel to the wind we obtain

$$
T_\parallel=\frac{2L}{a c_0(1-\beta^2)},\qquad
T_\perp=\frac{2L}{a c_0\sqrt{1-\beta^2}}.
$$

First-order wind terms cancel between outward and return trips. For source frequency $\nu_0=c_0/\lambda_0$ define signed fringe order $N(\theta)=\nu_0(T_A-T_B)$ and shift after 90° rotation $S=N(\theta)-N(\theta+\pi/2)$. For rigid arms in a weak wind of direction $\phi$ we get

$$
S \simeq \frac{2L}{a\lambda_0}\,\beta^2\cos(2(\theta-\phi)).
$$

At fixed effective wind speed, source frequency and geometric length in this world the amplitude thus scales approximately with $a^{-3}=(\rho/G)^{3/2}$. Reversing wind interchanges outbound and inbound paths. Round trips alone cannot determine wind sign.

**Resolving small time differences.** Write the actual arm endpoints as $L\mathbf d_i$ and set $Q_i=s(|\mathbf d_i|^2-1)+(\mathbf w\cdot\mathbf d_i/a)^2$. Rationalize the difference of square roots before multiplying by frequency. This preserves second-order terms even when the two floating-point round-trip times round to the same value.

$$
\Delta T=\frac{2L}{a c_0 s}
\frac{Q_A-Q_B}{\sqrt{s+Q_A}+\sqrt{s+Q_B}}.
$$

For nominal unit directions $\mathbf e_i$ the rigid case gives $Q_i=(\mathbf w\cdot\mathbf e_i/a)^2$. Inspired by [Lorentz's 1904 discussion of dimensional changes](https://en.wikisource.org/wiki/Electromagnetic_phenomena), `ArmLaw::Contracted` scales only length parallel to wind by $\sqrt{1-|\mathbf w|^2}$ as a control. Substitution of these endpoints gives $Q_i=(1-a^2)(\mathbf w\cdot\mathbf e_i/a)^2$. Geometry explains the zero result in the reference medium. Fixing the contraction reference at $c_0$ generally leaves a nonzero result when $a\ne1$. Clock transformations and relativistic electrodynamics in media are absent.

### Where must light strike a mirror to return?

`observe` assumes an ideal turnaround at the center of each mirror. `observe_planes` uses infinite plane mirrors perpendicular to each arm and solves for spots returning light to the splitter. In the spot calculation the mirrors deform with the arms. Write a nominal point on a mirror as $L(\mathbf e+z\mathbf t)$ with mirror tangent $\mathbf t$, $p=\mathbf w\cdot\mathbf e/a$ and $r=\mathbf w\cdot\mathbf t/a$. Set $b=1$ for rigidity and $b=1-a^2$ for contraction. The squared round-trip time above is proportional to

$
s(1+z^2)+b(p+zr)^2
$

The minimum occurs at $z=-bpr/(s+br^2)$. We independently check the reflected direction for light aimed there using the phase condition below. In CSV `plane_fringes` gives the fringe order with plane mirrors and `spot_offset_a_m` the offset from the center on A. In the reference medium with $|\mathbf w|=10^{-4}$, $L=11$ m and 45°, the spot moves about 55 nm off center even at zero phase difference.

### Checking the 1887 supplement from wavefronts

The [original supplement on page 342](https://en.wikisource.org/wiki/Page%3AOn_the_Relative_Motion_of_the_Earth_and_the_Luminiferous_Ether.djvu/10) separately considers 45° incidence on a moving mirror. `Wind::reflect` preserves tangential wavenumber and frequency in the mirror rest frame. We solve the same boundary conditions as in [the plane-wave phase matching derivation by Anglada et al., appendix A](https://www.aanda.org/articles/aa/pdf/2007/04/aa4320-05.pdf#page=12) using the dispersion relation of our medium.

Let $h=-\mathbf w\cdot\mathbf m/a$ denote the mirror's normal velocity ratio as seen from the aether. Write $q$ for the component of the incident unit normal perpendicular to the mirror and $t$ for the parallel component. The aether-frame frequency ratio $R$ and reflected normal are

$
R=\frac{(q-h)^2+t^2}{1-h^2},\qquad
q'=h-\frac{q-h}{R},\qquad t'=\frac{t}{R}.
$

Laboratory-fixed mirrors conserve laboratory frequency. The ratio $R$ is read by an observer traveling with the aether.

```sh
cargo test -p aether-optics --test wind supplement_tilt -- --nocapture
```

- **First mirror.** At 45° incidence the deflection from the stationary reflected direction is $2\arctan[\sqrt{2}h/(2-\sqrt{2}h)]$. Its second-order expansion $\sqrt{2}h+h^2$ agrees with the supplement. For $h=10^{-4}$ this gives about $1.41431357\times10^{-4}$ rad.
- **Second mirror.** Adding the two 45° approximations printed in the supplement leaves $2h^2=2\times10^{-8}$ rad. With two perfectly parallel mirrors in our model, feeding the updated wavefront into the second reflection restores the original direction and frequency. Substituting the first $q',t'$ into the second relation also gives frequency ratio $1/R$. This checks direction alone. Path length and ray position need not coincide. This proposal is separate from interference between perpendicular arms in the main paper.

## Reproducing the 1887 prediction and observational tables

The [original paper](https://en.wikisource.org/wiki/On_the_Relative_Motion_of_the_Earth_and_the_Luminiferous_Ether) reports an effective arm length of about 11 m or about 20 million wavelengths of yellow light. Use those two estimates to set a representative $\lambda_0=550$ nm. Approximate air by the reference medium with in-plane wind ratio $10^{-4}$. The original instrument folded the path over several mirrors, aligned under sodium light and measured with white light. We collapse the path into two equivalent arms. One rotation took about six minutes. Neglect rotation over the roughly 73 ns round trip. Only the synthetic data start with one arm parallel to the wind.

| Condition | $N$ at 0° | $N$ at 90° | $S$ on rotation |
| --- | ---: | ---: | ---: |
| Reference medium, no wind | 0 | 0 | 0 |
| Reference medium, rigid | +0.200000003 | −0.200000003 | 0.400000005 |
| Reference medium, contracted along motion | 0 | 0 | 0 |
| $\rho=2.25,\ G=1$, rigid | +0.675000019 | −0.675000019 | 1.350000038 |

The first time difference for rigid reference arms is $3.66920509\times10^{-16}$ seconds. **The historical prediction was 0.4 fringes.** The authors estimated the observed shift below one twentieth and probably below one fortieth of the prediction. The rigid model here also fails to account for their observation.

Transcribe the 17 already averaged readings in wavelength units for noon and evening separately from the [table on page 340](https://en.wikisource.org/wiki/Page%3AOn_the_Relative_Motion_of_the_Earth_and_the_Luminiferous_Ether.djvu/8). `mm1887` pairs them in `first` and `opposite`. Noon was counterclockwise and evening clockwise, hence $\theta_j=\pm j\pi/8$. Step one below reproduces the table. Steps two and three are our additional comparisons.

1. Average opposite headings using $F_j=(m_j+m_{j+8})/2$. For $j=0,\ldots,8$, `folded` reproduces the nine final averages in each printed series.
2. Subtract the line joining the endpoints using $z_j=F_j-F_0-j(F_8-F_0)/8$. The `residual` field records variation under that drift assumption.
3. Omit the repeated endpoint and compute $A=\sum_{j=0}^7 z_j\cos(2\theta_j)/4$ and $B=\sum_{j=0}^7 z_j\sin(2\theta_j)/4$. Then `second_harmonic` is $A\cos(2\theta)+B\sin(2\theta)$ and `peak_to_peak` the difference between maximum and minimum, $2\sqrt{A^2+B^2}$.

| Input | Peak-to-peak second harmonic (fringes) |
| --- | ---: |
| Synthetic rigid arms | 0.400000005 |
| Published noon table | 0.023133906 |
| Published evening table | 0.012505375 |
| Synthetic no wind and synthetic contraction | 0 |

Table rounding, mechanical drift and temperature changes cannot be separated here. The difference above is twice the amplitude. Its definition and reduction differ from the authors' graphical estimate. We infer neither aether detection nor wind speed from it.

## Adding single-photon detection

Following the two-path interferometer in [Grynberg, Aspect & Fabre on single-photon interference and detection, chapter 5](https://materias.df.uba.ar/cuanticaa2018c2/files/2012/07/grynberg_aspect_fabre_introduction_to_quantum_optics.pdf#page=413), apply the same 50:50 recombination to both returning modes. [Photon](../../research/aether-optics/src/photon.rs) treats one photon as a superposition of the two paths. Assume lossless arms, matched polarization and spatial profiles and one photon emitted at a time. Exactly one output clicks.

Time $\tau$ in source periods is zero halfway between the two returns. For a Gaussian packet with detection-time standard deviation $\sigma$ take amplitude $g(\tau)=(2\pi\sigma^2)^{-1/4}\exp[-\tau^2/(4\sigma^2)]$. Set $g_A=g(\tau-N/2)$ and $g_B=g(\tau+N/2)$. Write phase plate setting $b$ in cycles and path marker overlap $m$. With no marker $m=1$. Making the two paths fully distinguishable with `marked()` gives $m=0$.

$$
p_\pm(\tau)=\frac{g_A^2+g_B^2\ \pm\ 2m g_Ag_B\cos(2\pi(N+b))}{4},
\qquad
P_\pm=\frac{1\pm m e^{-N^2/(8\sigma^2)}\cos(2\pi(N+b))}{2}.
$$

`densities` returns time-resolved $p_\pm$ and `ports` returns integrated $P_\pm$. Temporal overlap reaches one in the monochromatic limit. This Gaussian envelope ignores dispersion. Widths below a period are numerical settings for testing temporal overlap. Interference weakens as packet centers separate. Orthogonal path markers give $P_+=P_-=1/2$. At any given time total density across the outputs is independent of phase.

`click` first samples time from $p_++p_-$ then selects one detector with conditional probability $p_\pm/(p_++p_-)$ at that time. Sampling a mixture of two Gaussians for time creates no path record. `--events` outputs 32 trials for each phase setting at each heading. The default width is one period. To convert `offset_periods` to seconds multiply by $\lambda_0/c_0$. For absolute return time add $(T_A+T_B)/2$.

### Can brightness alone reveal wind?

For monochromatic light in the rigid reference model, the dark-port probability is about 0.34549 at both 0° and 90°. Cosine loses the sign, leaving those two readings insufficient to reconstruct the shift. Use separate groups of trials at $b=0,-1/4$. With output differences $X,Y$, `phase_mod_1` gives $\operatorname{atan2}(Y,X)/(2\pi)$. Phase is recoverable modulo whole cycles.

- `fringes` gives the order computed from flight times. `quarter_turn` predicts a 90° rotation from that heading.
- `dark_clicks` and `dark_clicks_minus_quarter` count dark detections in 8,192 trials per setting using a reproducible fixed seed.
- `count_shift_from_start` uses counts alone. Take output difference $1-2n_\text{dark}/8192$ in each setting, subtract the nearest integer from each successive phase difference and accumulate. **Read the shift from 0° to 90° on the 90° row.** The reference gives 0.39777 fringes and high density 1.35209.
- A shift of half a cycle or more between marks can select the wrong integer. For $M$ trials, if $\sqrt{X^2+Y^2}\le 5/\sqrt M$, the example leaves subsequent cumulative values blank. This heuristic reduces confusion between noise and phase without a formal statistical test.

## Measuring reflection and delay by evolution alone

The [grid experiment](../../research/aether-optics/examples/wind_pulse.rs) shortens the 20-million-wavelength arms to two wavelengths at rest and raises wind speed to 25% of local wave speed. At $\rho=2.25,\ G=1$ we have $a=2/3$ and $|\mathbf w|=1/6$. The wind axis follows a grid diagonal. Here `angle_deg` is relative to that axis. Change the sign of `beta` to reverse wind.

1. At a laboratory-fixed splitter emit a carrier under a sine-to-the-fourth envelope for just three periods.
2. Advance three grids with a common source. One lacks a mirror. Each other grid has a partially reflecting line mirror ten wavelengths long at the end of one arm. Mirror points one cell apart exert force $-0.8u$ for displacement $u$. Return times, reflection angles and phase differences are left to the equations.
3. Subtract the mirror-free displacement at the splitter to extract scattered components $u_A,u_B$. Time is in source periods. In `--trace`, `bright` and `dark` are signed displacements $(u_A\pm u_B)/2$.
4. For each waveform compute $Z_i=\sum_j u_i(t_j)\exp(2\pi i t_j)$ and read $\arg(Z_A\overline{Z_B})/(2\pi)$. Rerun the grid from scratch at a 90° rotation. Separately estimate arrival by subtracting the emission centroid from $\sum t_j u_i^2/\sum u_i^2$.

| Cells per wavelength in material | Centroid difference (periods) | Shift after 90° (fringes) | Absolute difference from path formula (fringes) |
| ---: | ---: | ---: | ---: |
| 8 | 0.092586 | 0.239040 | 0.031929 |
| 12 | 0.123634 | 0.255511 | 0.015458 |
| 16 | 0.128117 | 0.258998 | 0.011971 |
| 24 | 0.130060 | 0.262302 | 0.008667 |
| Ideal plane mirror path | 0.135484 | 0.270969 | 0 |

The gap includes grid dispersion, interpolation, finite packet width and partial mirror response. Increasing cells per wavelength also changes the effect of mirror springs relative to wavelength. This table cannot isolate a convergence order. At 12 cells the windless shift is below $10^{-12}$ fringes. Rotating from 45° gives a residual of about 0.00113 fringes against an ideal zero. This checks a strong wind on short arms. Resolving a phase as small as the 1887 prediction directly on this grid remains open.

## Verification scope

```sh
cargo test -p aether-optics -- --test-threads=1
cargo test --release -p aether-optics --examples -- --test-threads=1
```

- [Moving grid tests](../../research/aether-optics/tests/wind.rs) check agreement with the stationary grid in zero wind, a moving material interface, interpolation, comoving energy and wavefront direction.
- Compare all four one-way times in the [earlier moving apparatus experiment](../../research/aether-optics/src/bin/light_lab/drift.rs) and in the present experiment with opposite wind.
- [Interferometer tests](../../research/aether-optics/tests/michelson.rs) check classical waves at square-law detectors, monochromatic photon probabilities, time-integrated finite packets, material changes, wind reversal and small second-order signals.
- Example tests check all 18 final averages from the published table, known drift in synthetic sequences, sampled counts and times and reflected-wave grid accuracy.

`MovingPlane` can translate a spatial distribution of density and modulus at uniform speed. Long paths in `Michelson` and packets in `Photon` assume a uniform nondispersive region and ideal overlap. Spatially varying flows, vorticity and material deformation are solved separately in [aether motion and communication](MOTION.md). This interferometer omits spatial misalignment from mirror or splitter tilt, white-light spectrum recovery and quantization of the full electromagnetic field. All are checks within the assumed digital space.
