#![forbid(unsafe_code)]
use aether_undertow::{Bend, Launch};
use std::f64::consts::PI;

#[test]
fn independent_directions_lose_their_light_and_return_together() {
    for l in Launch::ALL {
        let p = l.profile();
        let b = Bend {
            rate: 2. / p.half(),
        };
        let dark = PI / b.rate;
        for i in 0..97 {
            let x = i as f64 * p.length() / 97.;
            let r = b.read(&p, x, dark);
            assert!(r.light.abs() < 2e-14 && r.flux.abs() < 2e-14 && r.energy_flux.abs() < 2e-14);
            assert!((r.internal() - p.energy() / p.length()).abs() < 2e-14);
            let r = b.read(&p, x, 2. * dark);
            assert!((p.at(x) - r.light).abs() < 2e-14);
            assert!(r.internal().abs() < 2e-14);
        }
        for (a, v) in [(1., 0.), (0., -1.), (0.6, 0.8), (-0.1, 0.3)] {
            let (u, w) = b.shift(2. * dark);
            assert!((a * u + v * w).abs() < 4e-15)
        }
    }
}

#[test]
fn the_derivative_leak_closes_to_first_order() {
    let p = Launch::B.profile();
    let b = Bend { rate: 0.4 };
    let t = PI / b.rate;
    let h = 1e-3;
    let y = |s| p.light(7., b.span(s));
    assert!((y(t + h) - y(t - h)).abs() < 1e-14);
    assert!(((y(t + h) + y(t - h) - 2. * y(t)) / (h * h) + 3. / 25.).abs() < 1e-6)
}

#[test]
fn unrelated_rates_lose_the_perfect_return() {
    let b = Bend { rate: 0.5 };
    let dark = b.broadened(4., 2. * PI, 0.01, 128);
    let later = b.broadened(4., 4. * PI, 0.01, 128);
    assert!(dark > 0.004 && dark < 0.006);
    assert!(later > 0.99 && later < 1.);
    for i in 0..40 {
        let t = i as f64 / 4.;
        assert!((b.broadened(4., t, 0.5, 128) - b.broadened(4., t, 0.5, 256)).abs() < 2e-10)
    }
}

#[test]
fn projected_and_direct_sphere_agree() {
    let p = Launch::P.profile();
    for rate in [0., 0.5, -0.5] {
        let b = Bend { rate };
        for t in [0., 1., 2. * PI, 8., 4. * PI] {
            let v = b.read(&p, 1.375, t);
            let r = b.sphere(&p, 1.375, t, 320);
            for e in [
                v.light - r.light,
                v.energy - r.energy,
                v.flux - r.flux,
                v.energy_flux - r.energy_flux,
            ] {
                assert!(e.abs() < 6e-4, "rate {rate} t {t} error {e}");
            }
        }
    }
}
