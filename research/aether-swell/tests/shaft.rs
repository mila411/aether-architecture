use aether_swell::{
    crossing::{power, Crossing},
    shaft::{Motor, Range, Route::*},
};
fn contains(r: Range, v: f64) {
    assert!(r.low - 1e-11 <= v && v <= r.high + 1e-11, "{r:?} {v}")
}
#[test]
fn motion_of_the_first_shaft_can_stop_another_already_turning() {
    let pair = Motor::standard(Coupled);
    let diverted = Motor::standard(Diverted);
    let locked = Motor::standard(Locked);
    let front = pair.measure(4., 512).unwrap();
    let long = pair.measure(40., 4096).unwrap();
    let limit = pair.limits(16384).unwrap();
    println!("front {front:?} late {long:?} ranges {limit:?}");
    assert!(limit.first_at_front.low > 1. && limit.second.high < 1.);
    assert!(front.second > 0.3 && pair.at(4.).unwrap().arrived == 0.);
    for other in [locked, diverted] {
        assert!(other.limits(256).unwrap().second.low > 1.);
        assert_eq!(other.measure(4., 512).unwrap().second, front.second);
    }
    assert_eq!(locked.measure(40., 4096).unwrap().first, 0.);
    assert_eq!(diverted.measure(40., 4096).unwrap().first, long.first);
}
#[test]
fn conserve_at_every_port_and_compare_quadrature_to_bounds() {
    for route in [Coupled, Diverted, Locked] {
        for (z, d, p) in [
            (0., 0., 0.),
            (0.9, 2.25, -1.),
            (1., 4., 0.9),
            (3., 8., 0.9),
            (4., 15.9, 1.),
        ] {
            let pair = Motor::new(z, d, p, 0.45, route).unwrap();
            for j in 0..=100 {
                let t = f64::from(j) * 0.125;
                let x = pair.at(t).unwrap();
                assert!((x.supplied - x.speed - x.emitted.powi(2) - x.diverted).abs() < 1e-14);
                assert!(
                    (x.b * x.b + x.arrived.powi(2) - power(x.drive_b) - power(x.other)).abs()
                        < 1e-14
                );
                if j % 20 == 0 {
                    let sum = pair.measure(t, 512).unwrap();
                    assert!((sum.total() - Crossing::initial_energy()).abs() < 1e-10);
                }
            }
            let b = pair.limits(1024).unwrap();
            let sum = pair.measure(56., 4096).unwrap();
            contains(b.first, sum.first);
            contains(b.second, sum.second);
            contains(b.first_at_front, pair.measure(d, 1024).unwrap().first);
        }
    }
}
