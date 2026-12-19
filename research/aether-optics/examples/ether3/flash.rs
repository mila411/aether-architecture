//! Illuminate a *uniform* medium. Two disjoint flashes have identical
//! pointwise energy for either relative sign. No kick to q or p.
use super::{
    audit::spin_floor,
    light::envelope,
    math::*,
    medium::{rotating, Mesh},
    snapshot::neighbours,
    Result,
};
use aether_optics::matter::{Law, Site, Volume};

#[derive(Clone, Copy)]
struct Trial {
    mesh: Mesh,
    rotating: bool,
    g: f64,
    eps: f64,
}

impl Trial {
    fn start(self, relative: f64) -> Result<Volume> {
        let m = self.mesh;
        let law = Law {
            coupling: self.g,
            ..Law::default()
        };
        let background = if self.rotating {
            rotating(1., 0., law)
        } else {
            Site::default()
        };
        let mut v = Volume::from_fn(m.side, m.h(), law, |_| background)?;
        let shift = [3.5, 0., 0.];
        v.kick(|r, _| {
            let pulse = envelope(add(r, shift)) + relative * envelope(sub(r, shift));
            [0., 0., 0., self.eps * pulse]
        })?;
        Ok(v)
    }

    fn run(self) -> Result {
        let mesh = self.mesh;
        let mut even = self.start(1.)?;
        let mut odd = self.start(-1.)?;
        let (mut a, mut b) = (Transfer::default(), Transfer::default());
        for i in 0..=mesh.ticks * 8 {
            if i > 0 {
                a.observe(&even, mesh.dt());
                b.observe(&odd, mesh.dt());
                even.step(mesh.dt())?;
                odd.step(mesh.dt())?;
            }
            if i % (mesh.ticks / 2) != 0 {
                continue;
            }
            let mut difference = 0.;
            let mut largest = 0_f64;
            for (a, b) in even.sites().iter().zip(odd.sites()) {
                let d = a.spin() - b.spin();
                difference += d * d;
                largest = largest.max(d.abs());
            }
            let l2 = (difference * mesh.h().powi(3)).sqrt();
            let background = if self.rotating { "rotating" } else { "rest" };
            let time = i as f64 * mesh.dt();
            for (parity, v, flow) in [("even", &even, &a), ("odd", &odd, &b)] {
                let total = v.balance();
                let flux2 = v.spin_fluxes().map(|f| dot(f, f)).sum::<f64>() * mesh.h().powi(3);
                let (minimum, lower) = spin_floor(v);
                let [spin, rate, z] = centre(v);
                let [dx, dy, dz] = flow.net;
                let peak = flow.peak.max(central_signal(v));
                println!("{background},{},{},{},{},{},{parity},{time},{:.12},{:.12},{:.12},{minimum:.11e},{lower:.11e},{flux2:.11e},{spin:.15e},{rate:.11e},{z:.11e},{l2:.11e},{largest:.11e},{dx:.15e},{dy:.15e},{dz:.15e},{peak:.11e}",
                    mesh.side,mesh.width,mesh.ticks,self.g,self.eps,total.internal,total.light,total.spin);
            }
        }
        Ok(())
    }
}

// The average is the trilinear value at the origin of an even
// grid. On an odd grid all eight indices are the very same site.
fn at_origin(n: usize, read: impl Fn(usize) -> V) -> V {
    let mut sum = [0.; 3];
    let cells = [(n - 1) / 2, n / 2];
    for k in cells {
        for j in cells {
            for i in cells {
                sum = add(sum, read((k * n + j) * n + i));
            }
        }
    }
    mul(sum, 0.125)
}

fn centre(v: &Volume) -> V {
    at_origin(v.side(), |i| {
        let s = v.sites()[i];
        [s.spin(), s.rate, s.q[2]]
    })
}

fn central_signal(v: &Volume) -> f64 {
    let [w, dw, z] = at_origin(v.side(), |i| {
        let s = v.sites()[i];
        [s.w, s.rate, s.q[2]]
    });
    w.abs().max(dw.abs()).max(z.abs())
}

#[derive(Default)]
struct Transfer {
    net: V,
    peak: f64,
}

impl Transfer {
    // Predict the change in spin from neighbours alone, before the
    // actual step. Accumulate both faces on each axis using mid-drift q.
    fn observe(&mut self, v: &Volume, dt: f64) {
        let half = |i: usize| {
            let s = v.sites()[i];
            add(s.q, mul(s.p, 0.5 * dt))
        };
        let change = at_origin(v.side(), |i| {
            neighbours(i, v.side()).map(|[l, r]| cross(half(i), add(half(l), half(r)))[2])
        });
        self.net = add(
            self.net,
            mul(change, dt * (v.law().bond_speed / v.spacing()).powi(2)),
        );
        self.peak = self.peak.max(central_signal(v));
    }
}

fn on_site(n: usize) -> Mesh {
    let base = Mesh::new(n);
    Mesh {
        side: n + 1,
        width: base.width + base.h(),
        ..base
    }
}

// Retain the complete planar motion of the medium, but externally
// remove the optical variable and all axial motion. A diagnostic copy,
// never an unforced continuation of the original system.
fn planar(v: &Volume) -> Result<Volume> {
    let mut sites = v.sites().iter();
    Volume::from_fn(v.side(), v.spacing(), v.law(), |_| {
        let mut s = *sites.next().unwrap();
        s.q[2] = 0.;
        s.p[2] = 0.;
        s.w = 0.;
        s.rate = 0.;
        s
    })
}

// Both the second source and detector are on X = 0. Sample the actual
// central site. Retain a separate no-probe run to test for leakage.
fn trace(mesh: Mesh, mut v: Volume, amplitude: f64) -> Result<Vec<f64>> {
    v.kick(|pos, _| [0., 0., 0., amplitude * envelope(add(pos, [0., 4.5, 0.]))])?;
    let mut out = Vec::new();
    for tick in 0..=8 * mesh.ticks {
        if tick > 0 {
            v.step(mesh.dt())?;
        }
        out.push(v.sites()[v.sites().len() / 2].rate);
    }
    Ok(out)
}

fn readback(mesh: Mesh, g: f64, eps: f64, probe: f64) -> Result {
    assert_eq!(mesh.side % 2, 1);
    let trial = Trial {
        mesh,
        rotating: true,
        g,
        eps,
    };
    let mut odd = trial.start(-1.)?;
    // The uniform background at the same time has never seen a light
    // pulse. Its evolution is spatially constant, so a 3^3 cube suffices.
    let law = odd.law();
    let mut base = Volume::from_fn(3, mesh.h(), law, |_| rotating(1., 0., law))?;
    for _ in 0..8 * mesh.ticks {
        odd.step(mesh.dt())?;
        base.step(mesh.dt())?;
    }
    let no_probe = trace(mesh, odd.clone(), 0.)?;
    let reduced = trace(mesh, planar(&odd)?, probe)?;
    let full = trace(mesh, odd, probe)?;
    let baseline = Volume::from_fn(mesh.side, mesh.h(), law, |_| base.sites()[0])?;
    let reference = trace(mesh, baseline, probe)?;
    for i in 0..reference.len() {
        println!(
            "{},{},{},{g},{eps},{probe},{:.10},{:.14e},{:.14e},{:.14e},{:.14e}",
            mesh.side,
            mesh.width,
            mesh.ticks,
            i as f64 * mesh.dt(),
            reference[i] / probe,
            full[i] / probe,
            reduced[i] / probe,
            no_probe[i] / probe
        );
    }
    Ok(())
}

fn response(name: &str) -> Result {
    println!("side,width,ticks,coupling,epsilon,probe,elapsed,reference,full,planar,no_probe");
    match name {
        "read-check" => readback(on_site(24), 0.2, 1., 0.01),
        "read" => {
            for n in [48, 72, 96] {
                readback(on_site(n), 0.2, 1., 0.01)?;
            }
            readback(on_site(48), 0., 1., 0.01)?;
            readback(on_site(72), 0.2, 0.5, 0.01)?;
            readback(on_site(72), 0.2, 1., 0.001)
        }
        "read-time" => {
            readback(
                Mesh {
                    ticks: 48,
                    ..on_site(72)
                },
                0.2,
                1.,
                0.01,
            )?;
            readback(
                Mesh {
                    ticks: 32,
                    ..on_site(96)
                },
                0.2,
                1.,
                0.01,
            )?;
            readback(on_site(72), 0.2, 0.25, 0.01)
        }
        "read-verify" => {
            let base = on_site(72);
            readback(Mesh { ticks: 24, ..base }, 0.2, 1., 0.01)?;
            readback(
                Mesh {
                    side: 109,
                    width: 36. + base.h(),
                    ..base
                },
                0.2,
                1.,
                0.01,
            )?;
            readback(on_site(144), 0.2, 1., 0.01)
        }
        _ => Err("unknown readback trial"),
    }
}

// Even without a pulse the finite step changes the kinetic plus spring
// energy of a rotating background slightly. Measure that common contribution
// at the same h and dt. All sites remain identical, independent of volume.
fn baseline() -> Result {
    println!("side,width,ticks,time,density");
    let law = Law::default();
    let base = Mesh::new(72);
    for mesh in [
        Mesh::new(48),
        base,
        Mesh::new(96),
        Mesh::new(144),
        on_site(48),
        on_site(72),
        on_site(96),
        on_site(144),
        Mesh { ticks: 24, ..base },
        Mesh {
            side: 108,
            width: 36.,
            ..base
        },
    ] {
        let mut v = Volume::from_fn(3, mesh.h(), law, |_| rotating(1., 0., law))?;
        for i in 0..=mesh.ticks * 8 {
            if i > 0 {
                v.step(mesh.dt())?;
            }
            if i % (mesh.ticks / 2) == 0 {
                let density = v.balance().energy() / (3. * mesh.h()).powi(3);
                println!(
                    "{},{},{},{},{density:.16}",
                    mesh.side,
                    mesh.width,
                    mesh.ticks,
                    i as f64 * mesh.dt()
                );
            }
        }
    }
    Ok(())
}

pub fn experiment(name: Option<&str>) -> Result {
    if name == Some("baseline") {
        return baseline();
    }
    if let Some(tag @ ("read-check" | "read" | "read-verify" | "read-time")) = name {
        return response(tag);
    }
    println!("background,side,width,ticks,coupling,epsilon,parity,time,internal,light,spin,min_spin_site,spin_lower_bound,face_flux2,centre_spin,centre_rate,centre_z,spin_l2,spin_max,transfer_x,transfer_y,transfer_z,peak_signal");
    let run = |mesh, eps| {
        Trial {
            mesh,
            rotating: true,
            g: 0.2,
            eps,
        }
        .run()
    };
    match name {
        None | Some("check") => run(Mesh::new(24), 1.),
        Some("sample") => run(Mesh::new(48), 1.),
        Some("site-check") => run(on_site(24), 1.),
        Some("site") => {
            for n in [48, 72, 96, 144] {
                run(on_site(n), 1.)?;
            }
            Ok(())
        }
        Some("coarse" | "fine") => {
            let mesh = Mesh::new(if name == Some("coarse") { 48 } else { 72 });
            for eps in [0.125, 0.25, 0.5, 1., 2., 4., 8.] {
                run(mesh, eps)?;
            }
            for (rotating, g) in [(false, 0.2), (true, 0.)] {
                Trial {
                    mesh,
                    rotating,
                    g,
                    eps: 1.,
                }
                .run()?;
            }
            Ok(())
        }
        Some("verify") => {
            let base = Mesh::new(72);
            for mesh in [
                Mesh::new(96),
                Mesh { ticks: 24, ..base },
                Mesh {
                    side: 108,
                    width: 36.,
                    ..base
                },
                Mesh::new(144),
            ] {
                run(mesh, 1.)?;
            }
            Ok(())
        }
        _ => Err("see ether3 --help for flash trials"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn trial() -> Trial {
        Trial {
            mesh: Mesh::new(24),
            rotating: true,
            g: 0.2,
            eps: 1.,
        }
    }

    #[test]
    fn a_small_periodic_cell_reproduces_the_dark_background() {
        let mesh = on_site(12);
        let mut full = Trial {
            mesh,
            eps: 0.,
            ..trial()
        }
        .start(-1.)
        .unwrap();
        let law = full.law();
        let mut tile = Volume::from_fn(3, mesh.h(), law, |_| rotating(1., 0., law)).unwrap();
        for _ in 0..8 * mesh.ticks {
            full.step(mesh.dt()).unwrap();
            tile.step(mesh.dt()).unwrap();
            assert!(full.sites().iter().all(|&r| r == tile.sites()[0]));
        }
    }

    #[test]
    fn phase_needs_overlap_and_a_coupled_background() {
        let base = trial();
        for t in [
            base,
            Trial {
                rotating: false,
                ..base
            },
            Trial { g: 0., ..base },
        ] {
            let mut a = t.start(1.).unwrap();
            let mut b = t.start(-1.).unwrap();
            for (s, r) in a.sites().iter().zip(b.sites()) {
                assert_eq!(s.rate.abs(), r.rate.abs());
                assert_eq!((s.q, s.p, s.w), (r.q, r.p, r.w));
            }
            assert_eq!(a.balance(), b.balance());
            assert!(a.balance().light > 0.);
            for i in 1..=16 {
                a.step(t.mesh.dt()).unwrap();
                b.step(t.mesh.dt()).unwrap();
                if i == 1 || !t.rotating || t.g == 0. {
                    assert!(a
                        .sites()
                        .iter()
                        .zip(b.sites())
                        .all(|(s, r)| s.spin() == r.spin()));
                }
            }
            assert!(centre(&b)[1].abs() < 1e-15 && centre(&b)[2].abs() < 1e-15);
            assert!((centre(&a)[0] - centre(&b)[0]).abs() > 1e-8 || !t.rotating || t.g == 0.);
            if !t.rotating {
                assert_eq!(a.balance().internal, 0.);
            }
            if !t.rotating || t.g == 0. {
                assert!(a.spin_fluxes().all(|j| j == [0.; 3]));
            }
        }
    }

    #[test]
    fn planar_copy_retains_every_spin_and_no_residual_light() {
        let m = on_site(12);
        let mut field = Trial { mesh: m, ..trial() }.start(-1.).unwrap();
        for _ in 0..m.ticks * 4 {
            field.step(m.dt()).unwrap();
        }
        assert!(field.balance().light > 0.);
        assert!(field.sites().iter().any(|s| s.q[2] != 0.));
        let projected = planar(&field).unwrap();
        assert_eq!(projected.balance().light, 0.);
        assert!(field.spin_fluxes().eq(projected.spin_fluxes()));
        for (a, b) in field.sites().iter().zip(projected.sites()) {
            assert_eq!(a.spin(), b.spin());
        }
        assert!(trace(m, field, 0.).unwrap().iter().all(|&a| a == 0.));
        assert!(trace(m, projected, 0.).unwrap().iter().all(|&a| a == 0.));
    }
    #[test]
    fn spin_crosses_the_neighbours_of_an_optical_node() {
        let t = Trial {
            mesh: on_site(24),
            ..trial()
        };
        let mut v = t.start(-1.).unwrap();
        let mut flow = Transfer::default();
        let initial = centre(&v)[0];
        for _ in 0..24 {
            flow.observe(&v, t.mesh.dt());
            v.step(t.mesh.dt()).unwrap();
            let site = v.sites()[v.sites().len() / 2];
            assert_eq!([site.w, site.rate, site.q[2], site.p[2]], [0.; 4]);
            assert!((site.spin() - initial - flow.net.iter().sum::<f64>()).abs() < 1e-13);
        }
        assert_eq!(flow.peak, 0.);
        assert!((centre(&v)[0] - initial).abs() > 1e-6);
    }
    #[test]
    fn reversing_both_flashes_has_no_effect_on_planar_motion() {
        let t = trial();
        let mut a = t.start(-1.).unwrap();
        let mut b = Trial { eps: -t.eps, ..t }.start(-1.).unwrap();
        for _ in 0..16 {
            a.step(t.mesh.dt()).unwrap();
            b.step(t.mesh.dt()).unwrap();
        }
        for (s, r) in a.sites().iter().zip(b.sites()) {
            assert_eq!(s.q[..2], r.q[..2]);
            assert_eq!(s.p[..2], r.p[..2]);
            assert_eq!(
                [s.w, s.rate, s.q[2], s.p[2]],
                [-r.w, -r.rate, -r.q[2], -r.p[2]]
            );
        }
    }
}
