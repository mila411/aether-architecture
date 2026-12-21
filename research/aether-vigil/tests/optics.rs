use aether_vigil::{circulation::*, optics::*, *};

#[test]
fn the_whole_reference_and_each_output_have_to_be_paid() {
    let mut ear = Vigil::new(7);
    for i in 1..=300 {
        let x = match i % 31 {
            1 => H * 2.,
            5 => V * 2.,
            13 => -V,
            27 => H.turn(0.2),
            _ => DARK,
        };
        let available = ear.energy() + x.energy();
        let o = ear.contact(x);
        let paid = ear.energy() + o.sent.energy() + o.absorbed();
        assert!((available - paid).abs() < 1e-12);
        assert!((o.routed.energy() * 4. - o.body.report.energy()).abs() < 1e-13);
    }
}

#[test]
fn a_cavity_has_no_empty_flag_and_loses_the_orthogonal_beam() {
    let mut c = Cavity::default();
    let mut lost = 0.;
    for u in [H, V, H, -H, -V, V] {
        lost += c.enter(u).energy();
    }
    assert!((6. - lost - c.drain().energy()).abs() < 1e-12);
    assert_eq!(c.drain(), DARK);
}

#[test]
fn a_real_spring_carries_its_sense_of_turn_in_its_motion() {
    for seed in [H, V] {
        let mut a = Spring::default();
        for t in 1..=60 {
            let x = lab::packet(t, 1, 4, seed, if seed == H { V } else { H });
            let u = a.area();
            let (r, back) = a.contact(x, 1. / 64.);
            if t > 5 {
                let det = ((1.0_f64 - 1. / 16.) * (1. - 1. / 32.)).sqrt();
                assert!((a.area() - u * det).abs() < 1e-13);
                assert_eq!(a.area() > 0., seed == H);
            }
            assert!(r.energy() + back.energy() > 0.);
        }
    }
}

#[test]
fn circulation_can_survive_losing_the_count_of_excursions() {
    for pace in PACES {
        for (_, first, second) in lab::both() {
            let r = circulate(
                Pump {
                    first,
                    second,
                    ..Pump::default()
                },
                pace,
                384,
                |_, _, _, _| {},
            );
            assert_eq!(r.log.label(), if first == H { "hv" } else { "vh" });
            assert_eq!(
                r.log.runs,
                if matches!(pace, "slow" | "pause") {
                    2
                } else {
                    1
                }
            );
            assert!(r.meter.error < 1e-9);
        }
    }
}

#[test]
fn a_vanishing_circulation_is_no_promise_of_a_quiet_aperture() {
    let mut replies = 0;
    for d in [8., 16., 32., 64.] {
        replies += circulate(
            Pump {
                strength: d,
                link: 0.,
                ..Pump::default()
            },
            "even",
            384,
            |_, _, z, _| assert_eq!(z.area(), 0.),
        )
        .log
        .runs;
    }
    assert!(replies > 0);
}
