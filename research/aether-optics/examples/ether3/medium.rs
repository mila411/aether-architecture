//! Initial data only. After preparation every site obeys the same law.
//! This is an independently testable continuation of the rotor experiment,
//! not an identification of internal phase with fluid vorticity.
use super::{math::*, Result};
use aether_optics::matter::{Law, Site, Volume};

pub const WIDTH: f64 = 24.;
pub const OFFSET: V = [0.073, 0.123, -0.147];
const CORE: f64 = 0.85;

#[derive(Clone, Copy)]
struct C(f64, f64);

impl C {
    fn times(self, C(x, y): C) -> C {
        C(self.0 * x - self.1 * y, self.0 * y + self.1 * x)
    }
    fn soften(self, width: f64) -> C {
        let d = (self.0 * self.0 + self.1 * self.1 + width * width).sqrt();
        C(self.0 / d, self.1 / d)
    }
}

pub fn taper(r: f64, inner: f64, outer: f64) -> f64 {
    let u = ((outer - r) / (outer - inner)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn ring(rel: V, ring: Ring, t: f64) -> C {
    let r = ring.radius * t;
    let d = sub(rel, mul(ring.centre, t));
    // The sign makes grad(x) cross grad(y) agree with Ring::point.
    C(dot(d, d) - r * r, -2. * r * dot(d, ring.normal)).soften(2. * r * CORE * t)
}

fn trefoil([x, y, z]: V, a: f64, t: f64) -> C {
    let r2 = x * x + y * y + z * z;
    let d = r2 + a * a;
    let u = C((r2 - a * a) / d, 2. * a * z / d);
    let v = C(2. * a * x / d, 2. * a * y / d);
    let C(p, q) = u.times(u);
    let C(r, s) = v.times(v).times(v);
    C(p - r, q - s).soften(0.38 * t)
}

pub fn rotating(x: f64, y: f64, law: Law) -> Site {
    let omega = (1. - law.binding).sqrt();
    Site {
        q: [x, y, 0.],
        p: [-omega * y, omega * x, 0.],
        ..Site::default()
    }
}

#[derive(Clone, Copy)]
pub struct Mesh {
    pub side: usize,
    pub width: f64,
    pub ticks: usize,
    pub offset: V,
}

impl Mesh {
    pub fn new(side: usize) -> Self {
        assert_eq!(side % 12, 0);
        Self {
            side,
            width: WIDTH,
            ticks: side / 6,
            offset: OFFSET,
        }
    }
    pub fn h(self) -> f64 {
        self.width / self.side as f64
    }
    pub fn dt(self) -> f64 {
        1. / self.ticks as f64
    }
}

pub fn prepare(mesh: Mesh, law: Law, case: &str, r: f64) -> Result<Volume> {
    with_support(mesh, law, case, r, mesh.width)
}

pub fn with_support(mesh: Mesh, law: Law, case: &str, r: f64, span: f64) -> Result<Volume> {
    let tubes = match case {
        "erased" | "conjugate" => rings("linked", r),
        "trefoil" | "rest" | "uniform" => Vec::new(),
        _ => rings(case, r),
    };
    Volume::from_fn(mesh.side, mesh.h(), law, |p| {
        if case == "rest" {
            return Site::default();
        }
        let mut rel = sub(p, mesh.offset);
        for x in &mut rel {
            *x -= mesh.width * (*x / mesh.width).round();
        }
        // Smoothly compactify well outside the zero set. No edge forcing.
        let t = taper(norm(rel), 0.30 * span, 0.46 * span);
        let C(x, y) = if case == "trefoil" {
            trefoil(rel, r * t, t)
        } else {
            tubes
                .iter()
                .fold(C(1., 0.), |c, &a| c.times(ring(rel, a, t)))
        };
        let mut site = rotating(x, y, law);
        if case == "conjugate" {
            site.q[1] *= -1.;
            site.p[1] *= -1.;
        } else if case == "erased" {
            site = rotating((x * x + y * y).sqrt(), 0., law);
        }
        site
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::curve::measure;
    #[test]
    fn opposite_links_do_not_disappear_from_the_absolute_count() {
        let mesh = Mesh::new(36);
        let pair = |dx, case| {
            let side = Mesh {
                offset: add(OFFSET, [dx, 0., 0.]),
                ..mesh
            };
            with_support(side, Law::default(), case, 2., 12.).unwrap()
        };
        let left = pair(-6., "linked");
        let right = pair(6., "reversed");
        let mut sites = left.sites().iter().zip(right.sites());
        let whole = Volume::from_fn(mesh.side, mesh.h(), Law::default(), |[x, _, _]| {
            let (&a, &b) = sites.next().unwrap();
            if x < 0. {
                a
            } else {
                b
            }
        })
        .unwrap();
        for reflected in [false, true] {
            let t = measure(&whole, reflected).unwrap().topology;
            assert_eq!((t.count, t.signed, t.absolute), (4, 0, 2));
        }
    }

    #[test]
    fn recover_the_curves_without_seed_coordinates_even_across_the_seam() {
        for (case, count, link, knot) in [
            ("ring", 1, 0_i32, 0),
            ("linked", 2, 1, 0),
            ("reversed", 2, -1, 0),
            ("parallel", 2, 0, 0),
            ("trefoil", 1, 0, 1),
            ("conjugate", 2, 1, 0),
            ("erased", 0, 0, 0),
        ] {
            let mut mesh = Mesh::new(36);
            mesh.offset[0] += 11.;
            let r = if case == "trefoil" { 2.5 } else { 3. };
            let v = prepare(mesh, Law::default(), case, r).unwrap();
            for reflected in [false, true] {
                let a = measure(&v, reflected).unwrap();
                let t = a.topology;
                assert_eq!(
                    (t.count, t.winding, t.signed, t.absolute, t.coloured),
                    (count, 0, link, link.abs(), knot),
                    "{case}"
                );
                if count == 2 {
                    assert!((a.centre_gap.unwrap() - r).abs() < 0.2);
                }
            }
        }
    }
}

pub fn experiment(name: Option<&str>) -> Result {
    use super::snapshot::{header, Trial};
    let run = |mesh: Mesh, case: &str, r: f64, end, beta| {
        let v = prepare(
            mesh,
            Law {
                binding: beta,
                ..Law::default()
            },
            case,
            r,
        )?;
        let trial = Trial {
            mesh,
            case,
            radius: (r > 0.).then_some(r),
            seed: None,
            strength: None,
        };
        trial.evolve(v, end, 4)
    };
    header();
    match name {
        None | Some("check") => run(Mesh::new(24), "linked", 3., 4, 0.5),
        Some("initial") => {
            for n in [24, 48, 72, 96, 144] {
                for case in ["linked", "reversed", "parallel", "ring", "trefoil"] {
                    run(
                        Mesh::new(n),
                        case,
                        if case == "trefoil" { 2.5 } else { 3. },
                        0,
                        0.5,
                    )?;
                }
            }
            Ok(())
        }
        Some("coarse" | "fine") => {
            let mesh = Mesh::new(if name == Some("fine") { 72 } else { 48 });
            for case in ["rest", "uniform"] {
                run(mesh, case, 0., 1, 0.5)?;
            }
            for case in [
                "linked", "reversed", "parallel", "ring", "erased", "trefoil",
            ] {
                run(
                    mesh,
                    case,
                    if case == "trefoil" { 2.5 } else { 3. },
                    12,
                    0.5,
                )?;
            }
            for r in [2., 4.] {
                run(mesh, "linked", r, 12, 0.5)?;
            }
            run(mesh, "linked", 3., 12, 0.)
        }
        Some("verify") => {
            let base = Mesh::new(72);
            for mesh in [
                Mesh::new(96),
                Mesh { ticks: 24, ..base },
                Mesh {
                    width: 32.,
                    side: 96,
                    ..base
                },
                Mesh {
                    offset: add(OFFSET, [0.17, -0.13, 0.11]),
                    ..base
                },
            ] {
                for case in ["linked", "trefoil"] {
                    run(mesh, case, if case == "trefoil" { 2.5 } else { 3. }, 8, 0.5)?;
                }
            }
            Ok(())
        }
        _ => Err("choose check, initial, coarse, fine or verify"),
    }
}
