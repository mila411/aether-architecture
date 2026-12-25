#![forbid(unsafe_code)]
use aether_crease::{
    drive::{Route, Setup},
    instruments::audited,
    proof::{prove, Region, SCALE},
};
use std::process::{Command, Output};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_crease"))
        .env_clear()
        .args(args)
        .output()
        .unwrap()
}
fn reply(args: &[&str]) -> String {
    let p = run(args);
    assert!(p.status.success() && p.stderr.is_empty());
    String::from_utf8(p.stdout).unwrap()
}
#[test]
fn a_different_worker_with_the_same_upstream_history() {
    let a = Setup::named("positive").unwrap().run(128).unwrap();
    let b = Setup::named("negative").unwrap().run(128).unwrap();
    let neutral = Setup::named("neutral").unwrap().run(128).unwrap();
    for i in 0..=256 {
        let t = i as f64 / 4.;
        let x = a.at(t).unwrap();
        let y = b.at(t).unwrap();
        let z = neutral.at(t).unwrap();
        assert_eq!(x.delay, y.delay);
        assert_eq!(x.heat, y.heat);
        assert_eq!(x.launch, y.launch);
        assert_eq!(x.turns[0], y.turns[0]);
        assert_eq!(
            a.wall_record(t, 0.5).unwrap().witness,
            b.wall_record(t, 0.5).unwrap().witness
        );
        for i in 1..3 {
            assert!((2. * z.turns[i] - x.turns[i] - y.turns[i]).abs() < 1e-12)
        }
    }
    assert!(a.end().turns[2] > 1. && a.end().turns[1] < 1.);
    assert!(b.end().turns[1] > 1. && b.end().turns[2] < 1.);
}
#[test]
fn only_one_of_the_four_paths_selects_complementary_recipients() {
    for region in [Region::Positive, Region::Negative] {
        let c = prove(region, Route::Shared, 512).unwrap();
        assert!(c.no_return.high < SCALE);
        let positive = region == Region::Positive;
        let pick = if positive { [1, 0, 1] } else { [1, 1, 0] };
        assert_eq!(audited(Route::Shared, region), Ok(pick));
        for r in [Route::Pinned, Route::Matched, Route::Twins] {
            assert_eq!(
                audited(r, region),
                Ok(if positive { [1, 0, 0] } else { [1, 1, 1] })
            )
        }
    }
    let near = prove(Region::Neutral, Route::Shared, 512).unwrap().travel[2];
    assert!(near.low > 999 * SCALE / 1000 && near.high < SCALE);
}
#[test]
fn receipt_cannot_test_the_sign() {
    for name in ["positive", "negative", "nominal", "box"] {
        assert_eq!(reply(&["work", "shared", name]), "W\nW\n");
    }
    assert_eq!(reply(&["work", "shared", "meter"]), "W\n");
    assert_eq!(reply(&["work", "locked", "neutral"]), "");
}
#[test]
fn a_matched_port_supplies_information_without_a_label() {
    let single = reply(&["powers", "one", "0"]);
    assert_eq!(single, reply(&["powers", "two", "0"]));
    assert_ne!(
        reply(&["powers", "one", "0.5"]),
        reply(&["powers", "two", "0.5"])
    );
    assert_eq!(single.split_whitespace().count(), 2);
}
#[test]
fn a_mark_observer_gets_only_the_shaft_names_in_order() {
    assert_eq!(reply(&["race", "moving"]), "B\nC\n");
    assert_eq!(reply(&["race", "fixed"]), "C\nB\n");
}

#[test]
fn malformed_requests_cannot_be_interpreted_as_no_work() {
    for args in [
        &["work", "unknown", "box"][..],
        &["work", "pinned", "bad"],
        &["race", "unknown"],
        &["shaft", "meter", "NaN"],
        &["arms", "0", "1"],
        &["line", "two", "2"],
        &["echo", "two", "-1"],
    ] {
        let r = run(args);
        assert!(!r.status.success() && r.stdout.is_empty() && !r.stderr.is_empty());
    }
}
