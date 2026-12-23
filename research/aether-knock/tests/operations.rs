use aether_knock::{
    aperture::{ports, read, Action, Reception, Sign, Writer},
    letter::{send, Plan},
    medium::{Law, Line},
    train::{run, Cut},
};
#[test]
fn a_phase_probe_and_one_bit_of_timing_buy_correct_dark_intersection() {
    for length in 8..=39 {
        for s in [Sign::Plus, Sign::Minus] {
            let make = |plan| send(Line::new(length, Law::default()), s, plan, 1., 128);
            let blind = make(Plan::Blind);
            assert!(blind.delivered(s));
            assert_eq!(blind.cost, 4.015625);
            assert_eq!(blind.flying_at_payment, 0.);
            assert_eq!(blind.watch.first_deposit, 4.);
            let t = blind.decision.unwrap();
            assert_eq!(read(ports(blind.tape[t].got)), Reception::Read(s));
            assert!(blind.last.unwrap() < blind.watch.born.unwrap());
            assert_eq!(make(Plan::Together).delivered(s), length % 2 == 0);
            assert_eq!(make(Plan::Late).delivered(s), length % 2 == 1);
        }
    }
}
#[test]
fn a_previous_signal_does_not_supply_a_clock_and_conflict_cannot_be_a_sign() {
    let mut w = Writer::new(Sign::Minus);
    assert!(matches!(w.act([0, 0]), Action::Send(_)));
    for _ in 0..17 {
        assert!(matches!(w.act([0, 0]), Action::Send(_)));
    }
    assert_eq!(w.act([-511, 512]), Action::Stop);
    assert_eq!(w.act([-512, 512]), Action::Stop);
    assert_eq!(read([1, -1]), Reception::Conflict);
}
#[test]
fn a_correct_sign_can_survive_a_failed_operation() {
    let s = Sign::Plus;
    for (scale, reading) in [(0.99, Sign::Minus), (1.01, Sign::Plus)] {
        let result = send(Line::new(24, Law::default()), s, Plan::Blind, scale, 128);
        assert_eq!(result.reception, Reception::Read(reading));
        assert_eq!(result.decision, Some(45));
        assert!(result.flying_at_payment > 0.);
        assert!(!result.delivered(s));
    }
}
#[test]
fn passing_only_the_first_pair_is_insufficient_and_continuous_loss_inverts_the_final_turn() {
    let sample = |cut| {
        run(
            Law {
                exposure: 0.125,
                overlap: 0.16,
                ..Law::default()
            },
            2.5,
            [12; 3],
            96,
            cut,
            |_| {},
        )
    };
    let plain = sample(Cut::None);
    assert!(plain.slow() && plain.in_order());
    assert_eq!(plain.stages[0].at_payment, 0.);
    assert_eq!(plain.stages.map(|s| s.direction), [1, -1, 1]);
    for cut in [
        Cut::KeepFirst,
        Cut::StopFirst,
        Cut::Discharge,
        Cut::Intercept,
        Cut::EraseFirst,
    ] {
        let t = sample(cut);
        assert!(t.error < 1e-11);
        assert_eq!(t.stages[2].ever, 0);
    }
    let alt = sample(Cut::Quench);
    assert_eq!(alt.stages[1].ever, 0);
    assert!(alt.stages[1].removed > 0.);
    assert_eq!(alt.stages[2].direction, -1);
}
#[test]
fn energy_neutral_reversal_flips_the_orientation() {
    let run_with = |cut| {
        run(
            Law {
                exposure: 0.125,
                overlap: 0.16,
                ..Law::default()
            },
            2.5,
            [12; 3],
            96,
            cut,
            |_| {},
        )
    };
    let base = run_with(Cut::None);
    let turned = run_with(Cut::ReverseFirst);
    for (a, b) in base.stages.into_iter().zip(turned.stages) {
        assert_eq!(a.sent, b.sent);
        assert_eq!(a.watch.turned, b.watch.turned);
        assert_eq!(a.direction, -b.direction);
    }
}
