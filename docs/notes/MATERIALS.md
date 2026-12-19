# Material properties of aether and optical boundary conditions

**One world raises density. The other lowers stiffness to the same refractive index. Can an observer inside tell them apart?**

[Material](../../research/aether-optics/src/material.rs) has relative density $\rho$ and relative shear modulus $G$. Place these two properties and transverse displacement $u$ in space. After a force is applied, differences in displacement between neighbors determine force at the next time. There are no assigned destinations, light paths, reflection events or refracted angles.

## Using the Rust API

[Plane](../../research/aether-optics/src/plane.rs) is a finite two-dimensional space with independently specified properties at each point. This example increases density from $x+y=70$ onward.

```rust
use aether_optics::{Material, Plane, PointForce};

fn main() -> Result<(), &'static str> {
    let dense = Material::new(2.25, 1.)?;
    let mut space = Plane::from_fn(81, 61, |x, y| {
        if x + y < 70 { Material::REFERENCE } else { dense }
    })?;
    space.advance(&[PointForce { x: 30, y: 30, value: 1. }])?;
    let initial = space.energy();
    for _ in 0..20 {
        space.advance(&[])?;
    }
    let here = space.at(43, 30).unwrap();
    let flow = space.face_flux((42, 30), (43, 30)).unwrap();
    assert_eq!(here.material, dense);
    assert!((space.energy() / initial - 1.).abs() < 1e-12);
    println!("tick={} u={} flux={}", space.tick(), here.displacement, flow);
    Ok(())
}
```

- `from_fn` sets each point's properties once on creation. Pass an existing row-major array to `with_materials`. Placement of the properties determines interface shape.
- `advance` takes point forces acting for just one time step. Multiple sources add. Pass an empty slice after emission. Displacement on the entire perimeter is fixed to zero. `step` also permits direct driving of left-edge displacement.
- `at` returns properties, current displacement and velocity at the preceding half step. `face_flux` reads mechanical energy flux across a pair of neighbors, positive from the first to the second. Reversing the pair reverses the sign. Observation neither changes the field nor replays past light.
- `time_step()` is in units of time to traverse one cell at reference speed $c_0$. For spacing $\Delta x$, physical time is `tick()` × `time_step()` × $\Delta x/c_0$. Check the time step when comparing different materials.

[scatter](../../research/aether-optics/src/layers.rs) studies parallel layers with monochromatic light. Pass properties along the interface normal, cells per reference wavelength and incidence measured from the normal. Solve the steady response to continuous illumination directly.

```rust
use aether_optics::{Material, scatter};

fn main() -> Result<(), &'static str> {
    let a = Material::REFERENCE;
    let b = Material::new(2.25, 1.)?;
    let wave = scatter(&[a, a, b, b], 360, 30_f64.to_radians())?;
    let theta = wave.transmitted_angle.map(f64::to_degrees);
    println!("R={} T={} theta={theta:?}", wave.reflectance, wave.transmittance);
    assert!((wave.reflectance + wave.transmittance - 1.).abs() < 1e-10);
    Ok(())
}
```

Keep the outermost two cells at each end identical in material, assuming infinite continuation beyond that end. The interior allows any number of layers or continuous gradients. `wave.field` gives complex amplitude by position. `displacement(j, y, t)` returns displacement in cell $j$ at tangent coordinate $y$ in reference wavelengths and time $t$ in periods. `reflection_at(1.5)` gives complex reflected to incident amplitude ratio at the first interface above. Cell zero is centered at zero and the material changes starting at cell 2.

## Experiments and replication

Run at the repository root. Both examples need only the Rust standard library and write CSV to standard output. Use `--offline` when workspace dependency resolution is cached.

```sh
cargo run --release -p aether-optics --example pulse
cargo run -p aether-optics --example interface
cargo run -p aether-optics --example interface -- 1 1 2.25 1 30
cargo run -p aether-optics --example interface -- --sweep
cargo test -p aether-optics --test materials --test plane -- --test-threads=1 --nocapture
```

### Single flashes and late observation

[pulse.rs](../../research/aether-optics/examples/pulse.rs) drives one point $(112,128)$ for three periods followed by free evolution. The interface is at $x=151.5$. Measure displacement every step at $x=130,186$ at the same height. Compare a uniform reference control with two runs changing only material on the right. The shortest perimeter reflection path is at least 242 cells, too long to return to a probe within the 216 recorded steps.

| Right-hand $(\rho,G)$ | Refractive index | Incident-side displacement difference at peak magnitude | Time of peak absolute displacement on far side |
| --- | ---: | ---: | ---: |
| Reference $(1,1)$ | 1 | 0 | 102.000 |
| Dense $(2.25,1)$ | 1.5 | −0.009422 | 119.333 |
| Compliant $(1,4/9)$ | 1.5 | ＋0.008755 | 119.333 |

In both experiments the incident-side difference reaches peak magnitude at 88.667. **Even when the transmitted waves arrive together, the sign of the returning wave distinguishes the materials.** The difference compares two separately computed worlds. No separation of individual sources from one reading is assumed. A finite spreading wave from a point source gives a displacement difference distinct from plane-wave reflectance.

### Continuous light at an interface

[interface.rs](../../research/aether-optics/examples/interface.rs) takes `rho_A G_A rho_B G_B incidence_degrees`. With no arguments it tests 15 settings including controls and thin layers. `--sweep` measures all 25 ordered pairs of five materials and four thin layers at every degree from 0 to 89. Use 360 cells per reference wavelength $\lambda_0$. Selected results below show energy flux ratios as percentages.

| Incident → transmitted | Incidence | Refraction | Reflectance | Transmittance | Reflection phase |
| --- | ---: | ---: | ---: | ---: | ---: |
| Reference → dense | 0° | 0° | 4.0009% | 95.9991% | 180° |
| Reference → compliant | 0° | 0° | 3.9991% | 96.0009% | 0° |
| Reference → dense | 30° | 19.4708° | 5.7807% | 94.2193% | 180° |
| Reference → compliant | 30° | 19.4708° | 2.5242% | 97.4758% | 0° |
| Reference → $(2,2)$ | 30° | 29.9998° | 11.1111% | 88.8889% | 180° |
| Reference → $(1.5,2/3)$ | 0° | 0° | About 0% | About 100% | — |
| Dense → reference | 50° | — | 100% | About 0% | −60.826° |

Equal speeds with different impedances still reflect. At normal incidence a match in impedance eliminates reflection even across a speed change. At oblique incidence projections on the normal matter too. With refinement both the dense and compliant cases approach 4% reflectance at normal incidence. Phases −180° and 180° give the same direction.

The last row gives total internal reflection. Amplitude in the reference medium stays nonzero and falls to $1/e$ of its value every $0.28119\lambda_0$. Now give that medium finite thickness and put dense material beyond it again. At thicknesses of $1,\ 1/2,\ 1/4,\ 1/8$ wavelengths, transmittance is **0.2483%, 8.4450%, 42.7266% and 78.3250%** respectively. Compare [the evanescent field under total reflection with a nearby second interface](https://farside.ph.utexas.edu/teaching/jk1/Electromagnetism.pdf#page=164). Only the material array changed.

In CSV, `gap_lambda0` is intermediate layer B thickness, blank for a single A to B interface. `R` and `T` are fractions, `R_plus_T_minus_1` the signed residual. `phase_deg` is the phase difference at the first interface and `decay_lambda0` the decay length of transmitted amplitude. Unmeasurable angles, phases and decay lengths stay blank. Leave fractions unclamped to expose errors outside 0–1.

## Which aether is this?

[Whittaker, *A History of the Theories of Aether and Electricity*, chapter 5, printed pages 145 and 150–152](https://upload.wikimedia.org/wikisource/en/6/63/A_history_of_the_theories_of_aether_and_electricity._Whittacker_E.T._%281910%29.pdf) describes early Cauchy considering varying stiffness at fixed density and Green treating reflection across changes in inertia at fixed stiffness. We compare both with common boundary conditions. The experiment leaves aside each author's further assumptions about polarization and longitudinal waves.

In a stationary isotropic continuum allow displacement only normal to the $x,y$ plane. Use [continuity of displacement and shear stress for SH waves](https://web.gps.caltech.edu/~clay/Ge162/Ge162_lecture_notes.pdf#page=31) and [mechanical impedance and reflection at normal incidence](https://ocw.mit.edu/courses/2-57-nano-to-macro-transport-processes-spring-2012/2e4ecaa5cf55f03bcefbc8ccce79aed6_MIT2_57S12_lec_notes_2004.pdf#page=92). Set $c_0=1$ and $\rho_0=G_0=1$ in the reference system.

$$
\rho(\mathbf x)\,\partial_t^2 u=\nabla\cdot(G(\mathbf x)\nabla u)+f,\qquad
v=\sqrt{G/\rho},\qquad n=1/v,\qquad Z=\rho v=\sqrt{\rho G}.
$$

$v$ gives phase speed, $n$ relative refractive index and $Z$ mechanical transverse impedance. One refractive index can describe several materials. Where $G$ varies, updating with $v^2\nabla^2u$ alone loses the change in shear stress at an interface.

The optical correspondence is limited to one out-of-plane electric polarization $E_z$. With $\varepsilon_r=\rho,\ \mu_r=1/G$ the source-free wave equation and [Fresnel coefficients for electric field normal to the incidence plane](https://em.geosci.xyz/content/maxwell1_fundamentals/reflection_and_refraction/Fresnel_equations.html) correspond. Mechanical $Z$ then plays the role of electromagnetic **admittance**. Varying only density at $G=1$ corresponds to nonmagnetic dielectric material. Displacement and mechanical energy are normalized. Actual glass density and modulus cannot be inserted directly to predict its index.

### Local evolution

[Grid updates](../../research/aether-optics/src/plane.rs) use four axial neighbors $j$ and shared face moduli $G_{ij}$. Connecting two half cells in series gives the harmonic mean by adding their extensions under equal force. See also [harmonic averaging on heterogeneous elastic difference grids](https://archuleta.faculty.geol.ucsb.edu/library/pdf/2002-PMetal-BSSA.pdf).

$$
G_{ij} = \frac{2G_iG_j}{G_i+G_j},\qquad
u_i^{m+1}=2u_i^m-u_i^{m-1}+\frac{\Delta t^2}{\rho_i}
\left[\sum_{j\sim i}G_{ij}(u_j^m-u_i^m)+f_i^m\right].
$$

Cell spacing is one. Nodes on either side of a face experience equal and opposite forces. Let $S=\max_i\sum_{j\sim i}G_{ij}/\rho_i$. The mass-scaled stiffness matrix is similar to a symmetric positive semidefinite matrix. Absolute row sums bound its largest eigenvalue by $2S$. To leave margin under the central-difference condition $\Delta t^2\lambda_{\max}\le4$ set $\Delta t^2S=16/9$. In uniform reference material this recovers $\Delta t=2/3$. At large material contrasts maximum local speed alone cannot guarantee this bound.

Without external forces or perimeter motion, a discrete energy spanning two times is conserved. Write $\delta_{ij}u=u_j-u_i$ and count each face once.

$$
H^{m-1/2}=\frac12\sum_i \rho_i\left(\frac{u_i^m-u_i^{m-1}}{\Delta t}\right)^2+
\frac12\sum_{\langle i,j\rangle}G_{ij}\,\delta_{ij}u^m\,\delta_{ij}u^{m-1}.
$$

`energy()` returns this quantity. `face_flux` approximates $-G(\partial_t u)(\partial_x u)$ in the face-normal direction, averaging half-step velocities on either side and face strain at two times. Construction, evolution per step and total energy evaluation each scale linearly with cell count. Point observation takes constant time. Callers record past waveforms when needed.

### Monochromatic steady response

The [layer solver](../../research/aether-optics/src/layers.rs) substitutes $u=\operatorname{Re}\{U(x)\exp[i(k_y y-\omega t)]\}$ into the same force equation. In units of $\lambda_0$ and one period take $\omega=2\pi$, $k_y=\omega n_A\sin\theta_i$ and $N$ cells per reference wavelength, giving $h=1/N$. Tangential uniformity lets us separate the tangential wavenumber.

$$
G_{j,j+1}(U_{j+1}-U_j)-G_{j-1,j}(U_j-U_{j-1})
+h^2(\rho_j\omega^2-G_j k_y^2)U_j=0.
$$

In the uniform end regions the outward one-cell multiplier $q$ satisfies $q+q^{-1}=2-h^2[(\omega n)^2-k_y^2]$. Choose the outward propagating or decaying root. Introduce a unit incoming wave only on the incident side and solve the complex tridiagonal system by forward elimination and back substitution. Both time and memory scale linearly in cell count.

Infer normal wavenumber from adjacent cell phase differences. Mean normal flux is $\omega G_{j,j+1}\operatorname{Im}(\overline U_j U_{j+1})/(2h)$. Subtract the known incident field to measure reflected flux on the near side, then independently measure transmitted flux on the far side. Infer amplitude decay length under total reflection from two amplitudes in the far medium.

### Checks and limits

[Verification code](../../research/aether-optics/tests/materials.rs) independently computes the continuum solution for a single interface. For propagating waves let $n_A\sin\theta_i=n_B\sin\theta_t$ and $p=Z_A\cos\theta_i,\ q=Z_B\cos\theta_t$, giving

$$
R=\left(\frac{p-q}{p+q}\right)^2,\qquad T=\frac{4pq}{(p+q)^2}.
$$

- **Angle sweep.** Across 2,250 single interfaces maximum absolute error in reflectance or transmittance stays below $1.833\times10^{-5}$. Maximum absolute error in propagating refraction angle stays below $0.000532°$. In 360 symmetric thin layers the largest absolute transmittance error against an independent continuum multiple-reflection solution stays below $3.888\times10^{-5}$. Across 2,610 cases $\lvert R+T-1\rvert$ peaks near $5.24\times10^{-14}$. This checks discrete balance. Agreement with the continuum requires its own test.
- **Resolution.** At 30° from reference to dense material, 30, 60, 120 and 240 cells per reference wavelength give refraction angles of 19.4050°, 19.4547°, 19.4671° and 19.4702°. Error against 19.4712° in the continuum falls by about four with each halving of grid spacing.
- **Time evolution alone.** Send a short plane wave toward an interface tilted by 45°. Estimate the spatial gradient of peak arrival time at four transmitted points. Refraction is 28.028° against continuum 28.126°. For another normally incident pulse, integrating flux on source and far sides gives $R=0.038919,\ T=0.961081$. These values include a stepped approximation to the tilted interface and numerical dispersion.
- **Reciprocity.** Exchange source and probe in a grid with varying density and modulus. Under equal forces, verify displacement responses agree within absolute error $10^{-12}$ at each of 150 steps.
- **After source shutoff.** Emit at two locations in a [closed domain with curved interfaces and material gradients](../../research/aether-optics/tests/plane.rs). For each of 400 steps check relative error against initial energy below $10^{-12}$.

Values apply to the supplied conditions. Extreme property contrasts, underresolved wavelengths, near grazing incidence and very thick decaying regions can degrade accuracy. Time-domain edges are fixed. Simulating an open region requires enough margin to prevent reflected waves returning during observation. The steady calculation covers only parallel layers and monochromatic light. It omits the other polarization, longitudinal waves, absorption, frequency dispersion and moving or time-varying material. [Moving aether](WIND.md) translates the whole distribution uniformly past laboratory-fixed sources, mirrors and detectors. In [aether motion and communication](MOTION.md), material points with density and modulus move under light and stress. The next wave encounters the deformed medium.

The historical luminiferous aether is assumed to exist only inside this computational world. The [earlier optical experiments](LIGHT.md) and [message delivery rules](../../ARCHITECTURE.md) have separate scopes.
