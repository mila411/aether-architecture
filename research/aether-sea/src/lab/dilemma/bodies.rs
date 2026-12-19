use super::{law, material, num, Check, COLUMNS, FLOW, LINEAR};
use aether_sea::{prepare, Axes, Shear};

const FIELDS: &str =
    "count,x,area,peak_depletion,envelope_x,spin_fraction,px,heat,energy,shear,light,error";

// The threshold-defined centre can snap to a single site as a hole
// dissolves. Independently measure all remaining depletion on the torus.
fn envelope(sea: &aether_sea::Sea) -> Option<f64> {
    let nx = sea.shape()[0];
    let angle = std::f64::consts::TAU / nx as f64;
    let (mut a, mut b, mut mass) = (0., 0., 0.);
    for i in 0..nx {
        let weight = sea.samples()[i..]
            .iter()
            .step_by(nx)
            .map(|c| c.hollow().powi(2))
            .sum::<f64>();
        let (s, c) = (angle * (i as f64 - (nx / 2) as f64)).sin_cos();
        a += c * weight;
        b += s * weight;
        mass += weight;
    }
    (a.hypot(b) > 1e-8 * mass).then(|| b.atan2(a) * sea.spacing() / angle)
}

pub(super) struct Trial {
    pub n: usize,
    pub ticks: usize,
    pub ramp: f64,
    pub birth: bool,
    pub span: usize,
}

impl Default for Trial {
    fn default() -> Self {
        Self {
            n: 40,
            ticks: 40,
            ramp: 0.25,
            birth: false,
            span: 24,
        }
    }
}

pub(super) struct Outcome {
    pub x: Option<f64>,
    pub spin: f64,
    pub heat: f64,
    pub error: f64,
    initial_energy: f64,
    initial_px: f64,
    px: f64,
}

impl Trial {
    // At every integer time, look for a unique connected component.
    // A missing or split core has no position, including at the end.
    pub fn follow(&self, s: Shear, trace: Option<&str>) -> Check<Outcome> {
        let mut sea = if self.birth {
            prepare::cloud_in(self.n, 18., law(s), self.ramp, 0.85)?
        } else {
            // Compact support avoids a phase discontinuity at the seam.
            prepare::pair(
                [self.n; 2],
                18. / self.n as f64,
                law(s),
                [0.; 2],
                [self.ramp, 0.],
                0.,
                false,
            )?
        };
        let start = sea.budget();
        let mut heat = 0.;
        let mut previous = None;
        let mut x = 0.;
        for t in 0..=self.span {
            if t > 0 {
                heat += sea.advance(self.ticks, 1. / self.ticks as f64)?;
            }
            let holes = sea.patches();
            let one = match holes.as_slice() {
                [p] => {
                    let current = p.centre[0];
                    x += prepare::wrap(current - previous.unwrap_or(0.), 18.);
                    previous = Some(current);
                    Some(x)
                }
                _ => {
                    previous = None;
                    x = 0.;
                    None
                }
            };
            if t == self.span || (trace.is_some() && (t <= 2 || t % 4 == 0)) {
                let b = sea.budget();
                let spin = b.spin / start.spin;
                let error = (b.energy + heat - start.energy) / start.energy;
                if let Some(name) = trace {
                    let peak = sea.samples().iter().map(|c| c.hollow()).fold(0., f64::max);
                    let area = holes.iter().fold(0., |total, p| total + p.area);
                    let centre = num(envelope(&sea));
                    println!(
                        "{name},{},{},{},{},{},{t},{},{},{area:.9e},{peak:.9e},{centre},\
                         {spin:.9e},{:.9e},{heat:.9e},{:.9e},{:.9e},{:.9e},{error:.9e}",
                        material(s),
                        self.birth,
                        self.ramp,
                        self.n,
                        self.ticks,
                        holes.len(),
                        num(one),
                        b.momentum[0],
                        b.energy,
                        b.shear,
                        b.wave
                    );
                }
                if t == self.span {
                    return Ok(Outcome {
                        x: one,
                        spin,
                        heat,
                        error,
                        initial_energy: start.energy,
                        initial_px: start.momentum[0],
                        px: b.momentum[0],
                    });
                }
            }
        }
        unreachable!()
    }
}

pub(super) fn cases() -> Check {
    println!("case,{COLUMNS},birth,ramp,n,ticks,t,{FIELDS}");
    for (name, s) in [
        (
            "bypass",
            Shear {
                axes: Axes::Light,
                ..LINEAR
            },
        ),
        (
            "surface",
            Shear {
                axes: Axes::Surface,
                ..LINEAR
            },
        ),
        ("all", LINEAR),
        (
            "surface_flow",
            Shear {
                axes: Axes::Surface,
                ..FLOW
            },
        ),
        ("flow", FLOW),
    ] {
        for ramp in [0., 0.25] {
            Trial {
                ramp,
                ..Trial::default()
            }
            .follow(s, Some(name))?;
        }
        Trial {
            n: 60,
            ticks: 60,
            ..Trial::default()
        }
        .follow(s, Some(name))?;
    }
    for (name, s) in [("all", LINEAR), ("flow", FLOW)] {
        Trial {
            ramp: -0.25,
            ..Trial::default()
        }
        .follow(s, Some(name))?;
        Trial {
            birth: true,
            ..Trial::default()
        }
        .follow(s, Some(name))?;
        Trial {
            ticks: 80,
            ..Trial::default()
        }
        .follow(s, Some(name))?;
    }
    for (name, s) in [
        (
            "scaled_mass",
            Shear {
                rigidity: 16.,
                density: 1.,
                ..FLOW
            },
        ),
        (
            "density",
            Shear {
                density: 1.,
                ..FLOW
            },
        ),
        (
            "rigidity",
            Shear {
                rigidity: 1.,
                ..FLOW
            },
        ),
        (
            "less_flow",
            Shear {
                thinning: Some(1e-5),
                ..LINEAR
            },
        ),
        (
            "more_flow",
            Shear {
                thinning: Some(2e-7),
                ..LINEAR
            },
        ),
        (
            "fast_release",
            Shear {
                tau: 0.25,
                ..LINEAR
            },
        ),
        ("slow_release", Shear { tau: 8., ..LINEAR }),
    ] {
        Trial::default().follow(s, Some(name))?;
    }
    // Resolve the hardest medium again on a finer mesh and time grid.
    for (case, thin) in [
        ("stiff_fixed", FLOW.thinning),
        ("stiff_scaled", Some(3.125e-8)),
    ] {
        let stiff = Shear {
            density: 0.0625,
            rigidity: 16.,
            thinning: thin,
            ..LINEAR
        };
        Trial {
            n: 60,
            ticks: 192,
            ..Trial::default()
        }
        .follow(stiff, Some(case))?;
    }
    Ok(())
}

// The resting specimen also dissipates. Resolve the response even when
// the total displacement is much smaller than a mesh spacing. Reflect
// the preparation to separate directed motion from clock drift.
pub(super) fn slow() -> Check {
    println!(
        "case,{COLUMNS},n,ticks,ramp,x_plus,x_minus,free_v_over_c,x_over_free,\
         px_over_start,spin_fraction,rest_heat,extra_heat,extra_energy,differential_error"
    );
    for (n, ticks, ramps) in [
        (40, 40, &[0.25, 0.025, 0.0025, 0.0008][..]),
        (40, 80, &[0.0008][..]),
        (60, 60, &[0.0008][..]),
    ] {
        let run = |s, ramp| {
            Trial {
                n,
                ticks,
                ramp,
                ..Trial::default()
            }
            .follow(s, None)
        };
        let bypass = Shear {
            axes: Axes::Light,
            ..LINEAR
        };
        let references = ramps
            .iter()
            .map(|&k| {
                let x = run(bypass, k)?.x.ok_or("no reference core")?;
                let y = run(bypass, -k)?.x.ok_or("no reflected core")?;
                Ok(0.5 * (x - y))
            })
            .collect::<Check<Vec<_>>>()?;
        for (label, s) in [
            (
                "surface",
                Shear {
                    axes: Axes::Surface,
                    ..LINEAR
                },
            ),
            (
                "surface_flow",
                Shear {
                    axes: Axes::Surface,
                    ..FLOW
                },
            ),
            ("flow", FLOW),
        ] {
            let rest = run(s, 0.)?;
            for (&k, &reference) in ramps.iter().zip(&references) {
                let (a, b) = (run(s, k)?, run(s, -k)?);
                let distance = a.x.zip(b.x).map(|(x, y)| 0.5 * (x - y) / reference);
                let dp = (a.px - b.px) / (a.initial_px - b.initial_px);
                let dq = 0.5 * (a.heat + b.heat) - rest.heat;
                let de = 0.5 * (a.initial_energy + b.initial_energy) - rest.initial_energy;
                let residual = |o: &Outcome| o.initial_energy * o.error;
                let error = 0.5 * (residual(&a) + residual(&b)) - residual(&rest);
                println!(
                    "{label},{},{n},{ticks},{k},{},{},{:.10e},{},{dp:.10e},{:.10e},{:.10e},\
                     {dq:.10e},{de:.10e},{error:.10e}",
                    material(s),
                    num(a.x),
                    num(b.x),
                    reference / (24. * s.speed()),
                    num(distance),
                    0.5 * (a.spin + b.spin),
                    rest.heat
                );
            }
        }
    }
    Ok(())
}

pub(super) fn lifetime(refined: bool) -> Check {
    println!("case,{COLUMNS},birth,ramp,n,ticks,t,{FIELDS}");
    if refined {
        Trial {
            n: 60,
            ticks: 60,
            ramp: 0.0008,
            span: 320,
            ..Trial::default()
        }
        .follow(FLOW, Some("flow"))?;
        return Ok(());
    }
    for (name, s, ramp) in [
        (
            "bypass",
            Shear {
                axes: Axes::Light,
                ..LINEAR
            },
            0.0008,
        ),
        (
            "surface",
            Shear {
                axes: Axes::Surface,
                ..LINEAR
            },
            0.0008,
        ),
        ("still", FLOW, 0.),
        ("flow", FLOW, 0.0008),
        (
            "more_flow",
            Shear {
                thinning: Some(2e-7),
                ..FLOW
            },
            0.0008,
        ),
    ] {
        Trial {
            ramp,
            span: 320,
            ..Trial::default()
        }
        .follow(s, Some(name))?;
    }
    Ok(())
}
