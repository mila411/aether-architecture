use aether_knock::{
    bench::{survey, Drive},
    medium::{Law, Light, Rotor},
    record::Sample,
    search::{History, Kind},
    twins::*,
};

#[test]
fn a_real_turn_precedes_each_reading_but_only_one_is_still_above() {
    let law = material();
    let settings = aligned(law);
    for (n, s) in settings.into_iter().enumerate() {
        let prior = prepare(law, s, true);
        assert!(prior.former_turns >= 1. && law.energy(prior.first) > 1.);
        assert_eq!(prior.line.flying(), 0.);
        assert!((prior.paid - 128.).abs() < 1e-12);
        assert!((prior.paid - prior.collected - prior.removed - prior.line.energy()).abs() < 1e-11);
        assert_eq!(prior.line.bound() > 1., n == 0);
        let mut copy = prior.line;
        let cost = copy.replace(s.site, Rotor::default());
        assert!(cost < 0.);
        assert_eq!(copy.energy(), 0.);
    }
}
#[test]
fn nonempty_input_tapes_can_match_when_silence_would_separate_the_worlds() {
    let law = material();
    let settings = aligned(law);
    let x = matched_probe(law, settings[1]);
    let run = |beam, collect| settings.map(|s| listen(prepare(law, s, collect).line, beam, 12));
    let [a, b] = run(x, true);
    let [c, d] = run(0., true);
    assert_eq!(changed(&a, &b, Some(GAIN)), Some(DEADLINE));
    assert!(a[2].got.a.abs() > 0.2);
    assert_eq!(c[2].got, Light::DARK);
    assert_eq!(d[2].got, b[2].got);
    let [a, b] = run(-x, true);
    assert_eq!(changed(&a, &b, Some(GAIN)), Some(2));
    let [a, b] = run(x, false);
    assert_eq!(changed(&a, &b, Some(GAIN)), Some(0));
}
#[test]
fn the_remnant_emits_before_the_question_arrives_and_the_crossing_costs_nothing() {
    let l = material();
    let s = aligned(l)[1];
    let x = matched_probe(l, s);
    let mut line = prepare(l, s, true).line;
    for t in 0..3 {
        line.observe(
            if t == 0 {
                Light::new(x, 0.)
            } else {
                Light::DARK
            },
            false,
            |site, c| {
                if site == 3 && t == 0 {
                    assert_eq!(c.rays, Light::DARK);
                    assert_eq!(c.out.b, -x);
                    assert!(c.deposit() < 0.)
                }
                if site == 2 && t == 1 {
                    assert_eq!(c.rays, Light::new(x, -x));
                    assert_eq!(c.out, c.rays);
                    assert_eq!(c.after, Rotor::default());
                }
                if site == 3 && t == 2 {
                    assert_eq!(c.rays.a, x);
                }
            },
        );
    }
}
#[test]
fn same_dose_one_arm_and_opposite_phase_fail_the_intersection() {
    let a = Drive::pair(2.);
    let law = Law::default();
    for first in [
        Light::DARK,
        Light::new(2., -2.),
        Light::new(8_f64.sqrt(), 0.),
    ] {
        let z = survey(law, 24, Drive { first, ..a }, 64);
        assert_eq!(z.bound, 0.);
        assert_eq!(z.count, 0);
    }
    let z = survey(law, 24, a, 64);
    assert_eq!(z.first.first_deposit, 4.);
    assert!(z.first.unlit_turn);
    assert_eq!(survey(law, 25, a, 64).count, 0);
    assert_eq!(survey(law, 25, Drive { delay: 1, ..a }, 64).site, Some(13));
}
#[test]
fn two_earlier_launches_keep_all_their_light_and_give_five_matching_readings() {
    let case = |amplitude, age| {
        let mut h = History {
            exposure: 1. / 128.,
            site: 3,
            amplitude,
            age,
        }
        .fork()
        .unwrap();
        h.invert();
        h
    };
    let a = case(7.625, 15);
    let b = case(7.71875, 16);
    assert_eq!(a.classify(64), Kind::Active);
    assert_eq!(b.classify(64), Kind::Remnant);
    assert!(a.flying > 0. && b.flying > 0.);
    assert_eq!(a.got.code(64), b.got.code(64));
    assert_eq!(a.got.code(64).len(), 5);
    assert_ne!(a.got.code(4096), b.got.code(4096));
    assert_ne!(a.got.tape, b.got.tape);
    assert!(a.got.emitted > a.dark.emitted && b.got.emitted > b.dark.emitted);
    assert_ne!(a.reverse.code(64), b.reverse.code(64));
}
#[test]
fn no_detector_clipping_or_equality_of_missing_codes() {
    let mut s = Sample::default();
    assert!(s.read(0).is_none());
    for x in [f64::INFINITY, f64::NAN, 1e12] {
        s.got.a = x;
        assert!(s.read(GAIN).is_none());
    }
    s.got.a = -0.5 / f64::from(GAIN);
    assert_eq!(s.read(GAIN).unwrap().0[2], -1);
}
