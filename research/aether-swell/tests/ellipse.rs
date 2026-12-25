use aether_swell::{
    crossing::power,
    ellipse::{Arm::*, Orbit},
    loop_line::Shape::*,
};
use std::f64::consts::{PI, TAU};
#[test]
fn both_laws_have_zero_mean_and_identical_moving_bodies() {
    let mut totals = [0.; 2];
    for (j, shape) in [Single, Double].into_iter().enumerate() {
        let x = Orbit::new(shape, 0., PI / 3., Empty).unwrap();
        let mut frontier = vec![];
        let mut sum = [0.; 2];
        totals[j] = x.at(0.).unwrap().total();
        for i in 0..1200 {
            let p = x.at(3. * TAU * f64::from(i) / 1200.).unwrap();
            frontier.push(power(p.incoming[0]));
            sum[0] += p.incoming[0][0];
            sum[1] += p.incoming[0][1];
            assert!((p.total() - totals[j]).abs() < 1e-12);
            assert!(p.incoming.iter().all(|x| power(*x) > 0.999));
        }
        assert!(power(sum) < 1e-18);
        let count = (0..1200)
            .filter(|&i| {
                frontier[i] > frontier[(i + 1199) % 1200] && frontier[i] > frontier[(i + 1) % 1200]
            })
            .count();
        assert_eq!(count, j + 1);
    }
    assert!((totals[1] - totals[0]).abs() < 1e-12);
}
#[test]
fn reading_costs_the_odd_mode_without_ever_turning_the_light_off() {
    for arm in [Empty, Filled] {
        for eta in [0., 0.125, 0.75, 0.96] {
            let a = Orbit::new(Single, eta, PI / 3., arm).unwrap();
            let b = Orbit::new(Double, eta, PI / 3., arm).unwrap();
            for i in 0..=300 {
                let t = f64::from(i) * 0.125;
                let p = a.at(t).unwrap();
                let q = b.at(t).unwrap();
                assert_eq!(p.velocity, q.velocity);
                assert_eq!(p.on_ring, q.on_ring);
                assert_eq!(p.in_arm, q.in_arm);
                let incident =
                    |y: aether_swell::ellipse::Record| y.incoming.map(power).iter().sum::<f64>();
                assert!((incident(p) - incident(q)).abs() < 1e-13);
                for x in [a, b] {
                    let z = x.at(t).unwrap();
                    let later = x.at(t + TAU).unwrap();
                    assert!((x.at(0.).unwrap().total() - z.total()).abs() < 1e-11);
                    assert_eq!(z.power, x.reversed().at(t).unwrap().power);
                    assert_eq!(z.power, x.mirrored().at(t).unwrap().power);
                    for (o, u) in z.outgoing.into_iter().zip(later.incoming) {
                        assert!((o[0] - u[0]).hypot(o[1] - u[1]) < 1e-12);
                        assert!(power(u) > 0.999);
                    }
                }
                if (arm == Filled || t > PI / 3.) && eta > 0. && t > 0. {
                    assert!(
                        p.contrast() < 0. && q.contrast() > 0.,
                        "{arm:?} {eta} {t} {} {}",
                        p.contrast(),
                        q.contrast()
                    );
                } else {
                    assert_eq!(p.contrast(), q.contrast())
                }
            }
            if eta == 0.75 {
                println!(
                    "{arm:?} t=4 {} {} t=120 {} {}",
                    a.at(4.).unwrap().contrast(),
                    b.at(4.).unwrap().contrast(),
                    a.at(120.).unwrap().contrast(),
                    b.at(120.).unwrap().contrast()
                );
            }
        }
    }
}

#[test]
fn the_path_can_swap_the_two_outputs_or_erase_the_comparison() {
    for shape in [Single, Double] {
        for arm in [Filled, Empty] {
            for length in [0., PI / 3., 2. * PI / 3., PI] {
                let x = Orbit::new(shape, 0.75, length, arm).unwrap();
                let a = x.at(200.).unwrap();
                assert!((a.travel() - x.lifetime_travel()).abs() < 1e-10);
                assert!((a.total() - x.at(0.).unwrap().total()).abs() < 1e-11);
            }
        }
    }
    for eta in [0.1, 0.75, 0.96] {
        let angle = 2. * PI / 3.;
        let delta = |s| Orbit::new(s, eta, angle, Empty).unwrap().lifetime_travel();
        assert!((delta(Single) - delta(Double)).abs() < 1e-13);
    }
    for eta in [0., 0.5, 0.75, 0.96] {
        let x = Orbit::new(Double, eta, PI / 3., Empty).unwrap();
        println!("{eta} {}", x.lifetime_travel());
    }
}

#[test]
fn equal_prepared_energy_is_compatible_with_distinct_outputs() {
    for arm in [Empty, Filled] {
        let mut baseline = None;
        for eta in [0., f64::from_bits(1), 1e-6, 0.125, 0.5, 0.75, 0.96] {
            let x = Orbit::new(Double, eta, PI / 3., arm).unwrap().matched();
            assert!((x.prepared_odd() - PI).abs() < 1e-12);
            assert!(x.lifetime_travel().is_finite());
            let total = x.at(0.).unwrap().total();
            assert!((total - *baseline.get_or_insert(total)).abs() < 1e-11);
            assert!((x.at(64.).unwrap().total() - total).abs() < 1e-11);
            if eta > 0.5 {
                assert!((x.at(220.).unwrap().travel() - x.lifetime_travel()).abs() < 1e-9)
            }
        }
    }
    // Same geometry and incident amplitude, different losses.
    let length = TAU * ((2. + 7_f64.sqrt()) / 3.).log2();
    let a = Orbit::new(Double, 0.5, length, Filled).unwrap();
    let b = Orbit::new(Double, 0.75, length, Filled).unwrap();
    assert!((a.prepared_odd() - b.prepared_odd()).abs() < 1e-12);
    assert!((a.lifetime_travel() - b.lifetime_travel()).abs() > 0.1);
}
#[test]
fn ten_common_peaks_outlive_the_paid_distinction() {
    for shape in [Single, Double] {
        let x = Orbit::new(shape, 0.75, PI / 3., Empty).unwrap();
        for j in 0..2 {
            let y: Vec<_> = (0..=4800)
                .map(|i| power(x.at(120. + TAU * f64::from(i) / 1600.).unwrap().incoming[j]))
                .collect();
            assert_eq!(
                y.windows(3).filter(|v| v[0] < v[1] && v[1] > v[2]).count(),
                10
            );
        }
    }
}
#[test]
fn the_bead_and_delay_line_exchange_power_locally() {
    let tau = 3_f64.sqrt() * 3. / 5.;
    for arm in [Empty, Filled] {
        for eta in [0., 0.75, 0.96] {
            let x = Orbit::new(Double, eta, PI / 3., arm).unwrap();
            for t in [0.5, 2., 5., 13., 34.] {
                let z = x.at(t).unwrap();
                let dt = 1e-5;
                let a = x.at(t - dt).unwrap();
                let b = x.at(t + dt).unwrap();
                for i in 0..2 {
                    let acc = (b.velocity[i] - a.velocity[i]) / (2. * dt);
                    assert!(
                        (tau * acc + z.velocity[i] - z.incoming[0][i] - z.incoming[1][i]).abs()
                            < 2e-8
                    );
                    let rate = (b.stored[i] - a.stored[i]) / (2. * dt);
                    assert!((rate - z.power[i] + z.outputs()[i]).abs() < 2e-8);
                }
                let incoming = z.incoming.map(power).iter().sum::<f64>();
                let outgoing = z.outgoing.map(power).iter().sum::<f64>();
                let change = (b.kinetic - a.kinetic + b.in_arm - a.in_arm) / (2. * dt);
                assert!((incoming - outgoing - change - z.power.iter().sum::<f64>()).abs() < 2e-8)
            }
        }
    }
}
