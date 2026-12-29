#![forbid(unsafe_code)]
use aether_drum::{
    apparatus::{belt, DOSE},
    drum::{Bridge, Drum, Profile},
    field::{prepare, Field, Grid, Spot, SOURCE_MASS},
    lab::{follow, pair, read, trial, Audit},
    C,
};

#[test]
fn field_identity_survives_every_step() {
    let g = Grid::new(32).unwrap();
    let s = Spot::new(-0.25, 0., 0.5);
    let t = Spot::new(0., 0.125, -0.5);
    let source = |a: f64, b: f64| {
        Field::sample(g, 0.75, |x, z| {
            let u = s.value(g, x, z) + t.value(g, x, z);
            a * u + b * u
        })
        .unwrap()
    };
    let direct = source(1., 0.);
    let half = source(0.5, 0.5);
    let opposed = source(2., -1.);
    assert_eq!(direct, half);
    assert_eq!(direct, opposed);
    let track = |f| {
        let state = Drum::new(g, Profile::Cosine, belt()).unwrap();
        let mut bits = Vec::new();
        let run = follow(state, f, 1.25, Audit::EveryStep, |_, r| {
            for skin in r.skins {
                bits.extend(skin.right.iter().chain(&skin.left).map(|x| x.to_bits()));
            }
            for col in r.bend {
                bits.push(col.len() as u64);
                bits.extend(col.iter().map(|x| x.to_bits()));
            }
            bits.extend(r.transfer.iter().map(|x| x.to_bits()));
            bits.extend(r.emitted.iter().map(|s| s.a.to_bits()));
        })
        .unwrap();
        assert!(run.de < 5e-15 && run.dp < 5e-15);
        bits
    };
    let a = track(direct);
    assert!(a == track(half) && a == track(opposed))
}

#[test]
fn charge_the_cross_term_and_the_recoil() {
    let g = Grid::new(32).unwrap();
    let a = Spot::new(-1., 0., 0.5);
    let b = Spot {
        amplitude: -0.5,
        ..a
    };
    let zero = prepare(g, 0.5, &[a, b]).unwrap();
    assert_eq!(zero.charge().price, 0.);
    assert!(zero.priced(1.).is_err());
    let c = prepare(g, 0.5, &[a, a]).unwrap().charge();
    assert!((c.light - 1.).abs() < 5e-15);
    assert_eq!(c.recoil, -c.light / C);
    assert_eq!(c.price, c.light + c.recoil.powi(2) / (2. * SOURCE_MASS));
}

#[test]
fn disjoint_signs_leave_the_press_blind_but_change_the_signed_reply() {
    let g = Grid::new(32).unwrap();
    let run = |sign| {
        let mut s = Vec::new();
        let r = follow(
            Drum::new(g, Profile::Cosine, belt()).unwrap(),
            pair(g, 2., 0., DOSE, sign).unwrap(),
            4.,
            Audit::EveryStep,
            |_, f| s.extend_from_slice(f.emitted),
        )
        .unwrap();
        (r, s)
    };
    let (a, s) = run(1.);
    let (b, t) = run(-1.);
    assert_eq!(s.len(), t.len());
    assert_ne!(s, t);
    for (x, y) in s.iter().zip(t) {
        assert_eq!(x.i, y.i);
        assert_eq!(x.a, if g.x(x.i) > 0. { -y.a } else { y.a })
    }
    assert_eq!(a.ports, b.ports);
    assert_eq!(a.medium.skins(), b.medium.skins());
    assert_eq!(a.work_map, b.work_map);
    assert!(a.work > 0.);
}

#[test]
fn order_disappears_on_both_sides_of_the_encounter_and_returns_by_the_long_route() {
    let g = Grid::new(32).unwrap();
    let measure = |gap: f64| {
        trial(
            pair(g, 1., gap, DOSE, 1.).unwrap(),
            Profile::Cosine,
            Bridge::default(),
            gap.abs() + 1.,
        )
        .unwrap()
        .ports
    };
    for delay in [0., 0.5, 0.75, 3.25, 4., 8., 12., 16.] {
        let [l, r] = measure(delay);
        assert_eq!(l, r);
    }
    for delay in [1.5, 2., 2.5, 14., 18.] {
        let [l, r] = measure(delay);
        assert!(l > r);
        assert_eq!([r, l], measure(-delay));
    }
    assert_eq!(measure(2.), measure(14.));
    let near = measure(1.);
    assert!(near[0] > near[1]);
    assert_eq!(read(near, 2_f64.powi(-24)).unwrap(), "tie");
}

#[test]
fn field_cost_and_force_are_distinct() {
    let g = Grid::new(32).unwrap();
    let send = |half| {
        trial(
            pair(g, half, 0., DOSE, 1.).unwrap().priced(0.5).unwrap(),
            Profile::Cosine,
            Bridge::default(),
            1.,
        )
        .unwrap()
    };
    let (broad, narrow) = (send(2.), send(0.));
    assert!((broad.charge.price - narrow.charge.price).abs() < 2e-15);
    assert!(narrow.stores.front > 1.8 * broad.stores.front);
}

#[test]
fn a_shift_of_the_mesh_by_whole_sites_only_moves_the_answer() {
    let g = Grid::new(32).unwrap();
    let emit = |x| {
        trial(
            prepare(g, 0.5, &[Spot::new(x, 0., 0.5)]).unwrap(),
            Profile::Cosine,
            Bridge::default(),
            1.,
        )
        .unwrap()
    };
    let mut a = emit(0.);
    let b = emit(7.875);
    a.light_map.rotate_right(252);
    a.impulse_map.rotate_right(252);
    assert_eq!(a.light_map, b.light_map);
    assert_eq!(a.impulse_map, b.impulse_map);
}

#[test]
fn invalid_samples_and_incomplete_light_are_rejected() {
    let g = Grid::new(32).unwrap();
    assert!(Grid::new(7).is_err() && Grid::ring(32, 1).is_err());
    assert!(Field::sample(g, 0.5, |_, _| f64::NAN).is_err());
    assert!(Field::sample(g, g.h(), |_, _| 1e-160).is_err());
    let weak = Field::sample(g, g.h(), |x, _| if x == g.x(0) { 1e-140 } else { 1. }).unwrap();
    assert!(weak.priced(1e-100).is_err());
    assert!(pair(g, 1., 0.1, DOSE, 1.).is_err());
    assert!(prepare(g, 0.5, &[Spot::new(1., 0.5, 1.)]).is_err());
    let pulse = pair(g, 1., 0., DOSE, 1.).unwrap();
    assert!(trial(pulse, Profile::Cosine, Bridge::default(), 0.5).is_err());
    assert!(read([0., f64::NAN], 0.01).is_err() && read([1., 1.], 0.).is_err());
}
