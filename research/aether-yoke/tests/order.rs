#![forbid(unsafe_code)]
use aether_yoke::order::*;

fn trial(name: &str) -> Trial {
    run(Source::Named(name), 256, |_, _| {}).unwrap()
}

#[test]
fn an_order_operates_a_real_load() {
    let ab = trial("AB");
    let ba = trial("BA");
    for (a, b) in ab.points.iter().zip(&ba.points) {
        assert_eq!(a.at.incident, b.at.incident);
    }
    assert_eq!(ab.last.incident, [0.25, 0.25]);
    assert!((ab.last.delivered.energy - 0.012336).abs() < 1e-5);
    assert!(ab.last.delivered.paid() && ab.last.delivered.waste() > 0.);
    assert!(ba.last.delivered.energy < 1e-25 && !ba.last.delivered.paid());
    assert!(ab.when_dark.in_flight > 0. && !ab.when_dark.delivered.paid());
    assert!(ab.paid_at.unwrap() > 2.25);
    assert!((trial("gap").last.delivered.energy - ab.last.delivered.energy).abs() < 1e-12);
    for key in ["A", "B", "AA", "BB", "erase", "cross", "locked"] {
        assert!(trial(key).last.delivered.energy < 1e-25);
    }
}

#[test]
fn no_local_load_can_tell_a_single_arm_from_this_overlap() {
    let received = |s| {
        let mut data = Vec::new();
        run(Source::Named(s), 128, |_, v| data.push(v)).unwrap();
        data
    };
    assert_eq!(received("single"), received("together"));
    for key in ["single", "primed", "overlap"] {
        assert!(trial(key).last.delivered.paid());
    }
    let tip = trial("inverted").last.delivered;
    assert!((tip.position + trial("AB").last.delivered.position).abs() < 1e-13);
}
#[test]
fn delayed_equal_pulses_can_illuminate_a_dark_interval() {
    for opposed in [true, false] {
        let do_run = |lag| run(Source::Arms { lag, opposed }, 512, |_, _| {}).unwrap();
        let a = do_run(0.75);
        let b = do_run(-0.75);
        let c = do_run(0.);
        assert!(c.last.delivered.energy < 1e-25);
        assert_eq!(a.last.incident, c.last.incident);
        let p = a.when_dark;
        let q = a.last;
        let tails = (q.outgoing[0] - p.outgoing[0]) + (q.outgoing[1] - p.outgoing[1]);
        assert!(tails > 1e-7);
        assert!((tails + q.emitted - p.emitted + q.kinetic - p.kinetic).abs() < 1e-12);
        assert!((a.last.delivered.energy - b.last.delivered.energy).abs() < 1e-12);
        assert!((a.last.delivered.position + b.last.delivered.position).abs() < 1e-12);
    }
}

#[test]
fn matched_load_has_no_clock_and_cannot_pay_twice() {
    let mut load = Load::default();
    assert!(load.absorb(0.01, 1.).unwrap().is_some());
    assert_eq!(load.absorb(0.01, -1.).unwrap(), None);
    assert_eq!(load.held(), CATCH);
    assert_eq!(load.position, 0.);
    assert!(load.absorb(0.01, f64::NAN).is_err());
    assert!(run(Source::Lag(0.1), 64, |_, _| {}).is_err());
}
