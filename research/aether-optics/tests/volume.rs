use aether_optics::matter::{Lattice, Law, Site, Volume};
use std::f64::consts::TAU;

fn law() -> Law {
    Law {
        cohesion: 0.18,
        bond_speed: 0.83,
        coupling: -0.4,
        ..Law::default()
    }
}

fn state([x, y, z]: [f64; 3]) -> Site {
    Site {
        q: [
            0.4 * (x - z).cos(),
            0.21 * (y + z).sin(),
            0.1 * (z + x).cos(),
        ],
        p: [-0.12 * y.sin(), 0.25 * x.cos(), 0.1 * (y - x).sin()],
        w: 0.2 * (z - x - y).cos(),
        rate: 0.03 * (y + x + z).sin(),
    }
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a} versus {b}");
}

fn compare(a: Site, b: Site) {
    for (x, y) in a.q.into_iter().chain(a.p).zip(b.q.into_iter().chain(b.p)) {
        close(x, y, 2e-13);
    }
    close(a.w, b.w, 2e-13);
    close(a.rate, b.rate, 2e-13);
}

#[test]
fn a_uniform_extrusion_reproduces_the_sheet_in_every_layer() {
    let n = 9;
    let h = 0.45;
    let mut sheet = Lattice::from_fn(n, h, law(), |x, y| state([x, y, 0.])).unwrap();
    let mut cube = Volume::from_fn(n, h, law(), |[x, y, _]| state([x, y, 0.])).unwrap();
    for _ in 0..20 {
        sheet.step(0.06).unwrap();
        cube.step(0.06).unwrap();
    }
    assert_eq!(cube.law(), sheet.law());
    for layer in cube.sites().chunks_exact(n * n) {
        for (&a, &b) in layer.iter().zip(sheet.sites()) {
            compare(a, b);
        }
    }
    let a = cube.balance();
    let b = sheet.balance();
    let thickness = n as f64 * h;
    close(a.internal, b.internal * thickness, 2e-11);
    close(a.light, b.light * thickness, 2e-11);
    close(a.spin, b.spin * thickness, 2e-11);
}

#[test]
fn the_free_light_mode_has_the_discrete_z_dispersion() {
    let n = 11;
    let h = 0.6;
    let dt = 0.1;
    let k = 2. * TAU / (n as f64 * h);
    let mut cube = Volume::from_fn(n, h, law(), |[_, _, z]| Site {
        w: (k * z).cos(),
        ..Site::default()
    })
    .unwrap();
    let omega = 2. * cube.law().light_speed * (k * h * 0.5).sin() / h;
    let phase = 2. * (0.5 * omega * dt).asin();
    for _ in 0..33 {
        cube.step(dt).unwrap();
    }
    for ([_, _, z], s) in cube.samples() {
        close(s.w, (k * z).cos() * (33. * phase).cos(), 2e-14);
        assert_eq!(s.q, [0.; 3]);
    }
}

#[test]
fn the_mixed_spring_is_reversible_and_respects_spin() {
    let start = Volume::from_fn(9, 0.6, law(), state).unwrap();
    let initial = start.balance();
    let advance = |dt, steps| {
        let mut m = start.clone();
        for _ in 0..steps {
            m.step(dt).unwrap();
        }
        close(m.balance().spin, initial.spin, 1e-12);
        m
    };
    let mut coarse = advance(0.04, 20);
    let fine = advance(0.02, 40);
    let ratio = (coarse.balance().energy() - initial.energy())
        / (fine.balance().energy() - initial.energy());
    assert!((3.8..4.2).contains(&ratio), "{ratio}");
    let reverse = |m: &mut Volume| {
        m.kick(|_, s| [-2. * s.p[0], -2. * s.p[1], -2. * s.p[2], -2. * s.rate])
            .unwrap()
    };
    reverse(&mut coarse);
    for _ in 0..20 {
        coarse.step(0.04).unwrap();
    }
    reverse(&mut coarse);
    for (&a, &b) in start.sites().iter().zip(coarse.sites()) {
        compare(a, b);
    }
}

#[test]
fn failed_inputs_are_atomic_and_stability_bound_uses_all_three_axes() {
    for n in [2, usize::MAX] {
        assert!(Volume::from_fn(n, 1., law(), state).is_err());
    }
    assert!(Volume::from_fn(5, f64::NAN, law(), state).is_err());
    assert!(Volume::from_fn(5, 1., law(), |_| Site {
        rate: f64::NAN,
        ..Site::default()
    })
    .is_err());
    let mut v = Volume::from_fn(5, 1., Law::default(), state).unwrap();
    let mut original = v.clone();
    assert!(v.step(0.58).is_err());
    assert!(v
        .kick(|[x, _, _], _| if x > 1. { [f64::INFINITY; 4] } else { [1.; 4] })
        .is_err());
    assert_eq!(v.sites(), original.sites());
    v.step(0.1).unwrap();
    original.step(0.1).unwrap();
    assert_eq!(v.sites(), original.sites());
}

#[test]
fn spin_crossing_each_face_accounts_for_the_local_change_even_with_light() {
    let n = 7;
    let h = 0.55;
    let dt = 0.1;
    let start = Volume::from_fn(n, h, law(), state).unwrap();
    let mid = Volume::from_fn(n, h, law(), |p| {
        let mut s = state(p);
        for (x, v) in s.q.iter_mut().zip(s.p) {
            *x += v * dt * 0.5;
        }
        s
    })
    .unwrap();
    let flux = mid.spin_fluxes().collect::<Vec<_>>();
    let mut end = start.clone();
    end.step(dt).unwrap();
    for (i, (a, b)) in start.sites().iter().zip(end.sites()).enumerate() {
        let mut change = 0.;
        for (d, stride) in [1, n, n * n].into_iter().enumerate() {
            let back = if (i / stride) % n == 0 {
                i + stride * (n - 1)
            } else {
                i - stride
            };
            change += dt * (flux[back][d] - flux[i][d]) / h;
        }
        close(b.spin() - a.spin(), change, 2e-16);
    }
}

#[test]
fn local_volume_readings_match_face_fluxes_and_interpolate_before_dividing() {
    let n = 7;
    let h = 0.5;
    let v = Volume::from_fn(n, h, law(), |[x, y, z]| Site {
        q: [2. + 0.1 * x, 0.2 * y + 0.12 * z, x * y],
        p: [0., 2. + 0.3 * x, z],
        w: y - 2. * z,
        rate: x + z,
    })
    .unwrap();
    let flux: Vec<_> = v.spin_fluxes().collect();
    for (i, (p, s)) in v.samples().enumerate() {
        let r = v.read(p).unwrap();
        compare(r.site, s);
        close(r.spin, s.spin(), 1e-14);
        for (axis, stride) in [1, n, n * n].into_iter().enumerate() {
            let prev = if (i / stride) % n == 0 {
                i + (n - 1) * stride
            } else {
                i - stride
            };
            close(
                r.current[axis],
                0.5 * (flux[i][axis] + flux[prev][axis]),
                1e-14,
            );
        }
    }
    let r = v.read([0.25, -0.25, 0.25]).unwrap();
    let mut spin = 0.;
    let mut current = [0.; 3];
    for x in [0., h] {
        for y in [-h, 0.] {
            for z in [0., h] {
                let corner = v.read([x, y, z]).unwrap();
                spin += corner.spin / 8.;
                for (j, f) in current.iter_mut().zip(corner.current) {
                    *j += f / 8.;
                }
            }
        }
    }
    close(r.spin, spin, 1e-14);
    assert!((r.spin - r.site.spin()).abs() > 1e-4);
    close(r.site.q[2], -0.0625, 1e-14);
    close(r.site.w, -0.75, 1e-14);
    close(r.site.rate, 0.5, 1e-14);
    for (u, f) in r.transport(0.).unwrap().into_iter().zip(current) {
        close(u, f / spin, 1e-14);
    }
    for floor in [r.spin, r.spin + 1., -1., f64::NAN] {
        assert!(r.transport(floor).is_none());
    }
    for x in [1.501, -1.501, f64::NAN, f64::INFINITY] {
        assert!(v.read([0., x, 0.]).is_none());
    }
}
