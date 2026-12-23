#![forbid(unsafe_code)]
use aether_ebb::{preparation::aperture, Field};
fn section(mut u: Field, mut t: f64) -> Field {
    loop {
        let f = u.flight().unwrap();
        match f.duration() {
            Some(s) if s < t => {
                t -= s;
                u = f.next().unwrap().unwrap();
            }
            _ => return f.at(t).unwrap(),
        }
    }
}
fn flat(u: &Field) -> f64 {
    u.parts()
        .iter()
        .filter(|a| a.start == 0. && a.finish == 0.)
        .map(|a| a.width)
        .sum()
}
#[test]
fn a_flat_interval_can_last_while_both_shocks_are_still_moving_light() {
    for k in [0, 10, 24, 51, 54, 57, 100, 250] {
        let t = 2f64.powi(k);
        let u = section(aperture(0.).unwrap(), t);
        assert_eq!(u.shocks(), 2);
        assert_eq!(flat(&u), 4.);
        assert!((u.energy() * (1. + t).powi(2) - 16. / 3.).abs() < 1e-13);
    }
}
#[test]
fn an_imbalance_of_one_step_reaches_the_plateau_from_both_sides() {
    for k in 3..=52 {
        let d = 2f64.powi(-k);
        let t = 12.5 / d - 1.;
        let u = aperture(-d).unwrap();
        for turn in [0, 3, 7] {
            let mut arcs = u.parts().to_vec();
            arcs.rotate_left(turn);
            let a = Field::new(arcs).unwrap();
            let v = section(a.clone(), t);
            let r = section(section(a, t / 4.), 3. * t / 4.);
            for x in [&v, &r] {
                let expected = 7. - (25. + 2. * d * d).sqrt();
                assert!((flat(x) - expected).abs() < 1e-11, "{k}: {x:?}");
                assert_eq!(x.shocks(), 2);
            }
        }
        assert_eq!(flat(&section(aperture(d).unwrap(), t)), 4.);
    }
}
