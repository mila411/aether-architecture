#![forbid(unsafe_code)]
use aether_ebb::{gauge, preparation::fork, Arc, Field};

#[test]
fn no_saving_is_needed_for_a_fading_response() {
    assert_eq!(gauge(fork(0.).unwrap(), 4.5).unwrap().work, 0.);
    for k in 1..=51 {
        let d = 2f64.powi(-k);
        for sign in [1., -1.] {
            let y = gauge(fork(sign * d).unwrap(), 4.5).unwrap();
            assert_eq!(y.onset, Some(3. / d - 0.5));
            assert!((y.work / d.powi(2) - 37. / 64.).abs() < 1e-14);
        }
    }
}
#[test]
fn a_single_focus_can_fool_the_material() {
    let u = Field::through(6., &[-1., 1.]).unwrap();
    let y = gauge(u, 4.5).unwrap();
    assert_eq!(y.onset, Some(1.5));
    assert_eq!(y.work, 37. / 64.);
}
#[test]
fn the_same_span_survives_unequal_expansion() {
    let u = Field::new(vec![
        Arc {
            width: 3.,
            start: 0.,
            finish: 1.,
        },
        Arc {
            width: 3.,
            start: -2.,
            finish: 0.,
        },
    ])
    .unwrap();
    let f = u.flight().unwrap();
    let g = f.fluxes()[1];
    let r = g.span().unwrap();
    for t in [0.25, 0.5, 1., 2., 4.] {
        let v = f.at(t).unwrap();
        let q = v.flight().unwrap().fluxes()[1].span().unwrap();
        assert!((q - r).abs() < 1e-12);
    }
}
