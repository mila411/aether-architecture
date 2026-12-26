#![forbid(unsafe_code)]
use aether_selvage::{
    law::{Material, Motion},
    load::{Installation, Load},
    Pair,
};

fn near(a: f64, b: f64, eps: f64) {
    assert!((a - b).abs() < eps, "{a} != {b}");
}

fn position(q: Motion) -> [Pair; 2] {
    let (s, c) = q.angle.0.sin_cos();
    let v = q.x[1].rotate(q.angle.1);
    [q.x[0] * c + v * s, v * c - q.x[0] * s]
}

#[test]
fn moving_end_work_and_torque_are_paid_locally() {
    for drift in [-0.5, 0., 0.25, 0.5] {
        for mobility in [0., 0.1, 1.] {
            for i in 0..31 {
                let z = i as f64 * 0.23;
                let (a, b) = z.sin_cos();
                let m = Material {
                    mobility: Pair(mobility, 0.25),
                    drift,
                    ..Material::FREE
                };
                let q = Motion {
                    x: [Pair(a, b), Pair(a - b, a + b) * 0.4],
                    angle: Pair(z, 1. - z * 0.9),
                    rate: Pair(a * 0.8, b * 0.65),
                    stretch: Pair(1., 0.1),
                };
                let f = [Pair(0.5, 1.7), Pair(a + 0.4, b - 0.3)];
                let c = q.meet(m, f).unwrap();
                let l = c.flux;
                let k = c.change.rate.dot(q.rate) * 0.1;
                near(l.received.sum(), l.spent() + k, 1e-13);
                near(
                    m.scale().dot(l.received),
                    Pair(1. + drift, 1. - drift).dot(l.reflected)
                        + l.drag.sum()
                        + l.brake.sum()
                        + l.loads.sum()
                        + k,
                    1e-13,
                );
                near(c.change.stretch.0, c.pressure.0 * mobility, 1e-13);
                near(c.change.stretch.1, c.pressure.1 * 0.25, 1e-13);
                // Differentiate the actual outgoing positions directly.
                let shift = |h: f64| {
                    position(Motion {
                        angle: q.angle + q.rate * h,
                        x: [q.x[0] + c.change.x[0] * h, q.x[1] + c.change.x[1] * h],
                        ..q
                    })
                };
                let s = 1e-5;
                let (lo, hi) = (shift(-s), shift(s));
                let mut twist = 0.;
                for j in 0..2 {
                    assert!(((hi[j] - lo[j]) * (0.5 / s) - c.outgoing[j]).norm2() < 1e-17);
                    let (u, w) = if j == 0 {
                        (drift, c.change.stretch.0)
                    } else {
                        (-drift, c.change.stretch.1)
                    };
                    let v = u + w;
                    let incoming = f[j] * ((1. - v) / (1. - u));
                    let reflected = c.return_wave[j] * (1. + v);
                    assert!((incoming + reflected - c.change.x[j]).norm2() < 1e-25);
                    twist += q.x[j].area(incoming - reflected) - position(q)[j].area(c.outgoing[j]);
                }
                near(twist, 0., 1e-13);
                near(
                    c.torque.1,
                    -q.x[1].area(
                        c.change.x[1] - c.return_wave[1] * (2. * (1. - drift + c.change.stretch.1)),
                    ),
                    1e-13,
                );
            }
        }
    }
}

#[test]
fn recoil_can_radiate_even_without_new_light() {
    let m = Material::FREE;
    let q = Motion {
        x: [Pair(0.3, -0.8), Pair(0.2, 0.1)],
        rate: Pair(0.3, 0.4),
        ..m.birth().unwrap()
    };
    let c = q.meet(m, [Pair::ZERO; 2]).unwrap();
    assert!(c.flux.reflected.sum() > 0. && c.flux.loads.sum() > 0. && c.flux.drag.sum() > 0.);
    near(c.flux.spent(), -q.rate.dot(c.change.rate) * 0.1, 1e-14);
}

#[test]
fn the_two_resistances_and_their_letters_spend_the_same_ray_once() {
    for load in [Load::Ports, Load::Drag(0.125)] {
        for cost in [0., 1. / 32., 1. / 8.] {
            let m = Installation {
                load,
                report: cost,
                ..Installation::JOINED
            };
            for p in [
                Pair::ZERO,
                Pair(1e-10, 0.),
                Pair(0.01, 0.012),
                Pair(1.6, 0.4),
            ] {
                let r = m.rate(p);
                near(r.work.sum() + r.sent.sum(), p.sum(), 1e-14);
                near(r.delivered.sum() + r.heat.sum(), r.sent.sum(), 1e-14);
                near(r.sent.sum() * m.price, r.work.sum() * cost, 1e-14);
                let v = Installation::MOBILITY * r.delivered.0;
                near(v, Installation::MOBILITY * r.sent.0 * (1. - v), 1e-14);
            }
        }
    }
}

#[test]
fn invalid_and_supersonic_inputs_fail_closed() {
    let m = Material::FREE;
    let q = m.birth().unwrap();
    assert!(q.meet(m, [Pair(f64::NAN, 0.); 2]).is_err());
    assert!(Material { drift: 0.9, ..m }.birth().is_err());
    assert!(Motion {
        rate: Pair(100., 0.),
        x: [Pair::ZERO, Pair(1., 0.)],
        ..q
    }
    .meet(m, [Pair::ZERO; 2])
    .is_err());
    assert!(Installation {
        report: 1e-100,
        ..Installation::JOINED
    }
    .validate()
    .is_err());
    assert!(Installation {
        load: Load::Drag(-1.),
        ..Installation::JOINED
    }
    .validate()
    .is_err());
}
