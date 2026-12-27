#![forbid(unsafe_code)]
use aether_yoke::{isolation::experiment, STROKE};

#[test]
fn locking_one_component_does_not_retime_the_lamps() {
    let fixed = experiment("locked", 1., 256).unwrap();
    for key in ["locked", "locked-soft", "free", "free-soft"] {
        let r = experiment(key, 1., 256).unwrap();
        assert_eq!(r.clock.triggers(), fixed.clock.triggers());
        assert_eq!(r.posts.account.lamp_inputs, fixed.posts.account.lamp_inputs);
        assert!(r.clock.account.error.abs() < 1e-10 && r.posts.account.error.abs() < 1e-10);
        assert_eq!(r.posts.hands[1].closure.is_some(), key.starts_with("free"));
        assert_eq!(r.posts.hands[0].stroke.is_some(), key.starts_with("free"));
        assert_eq!(r.posts.account.slide_work[0], 0.);
    }
}

#[test]
fn the_only_bill_to_reach_the_joint_came_from_the_receiver() {
    let get = |key, f| experiment(key, f, 256).unwrap();
    let off = get("light", 0.);
    let on = get("light", 1.);
    let [l, r] = on.posts.hands;
    assert_eq!(off.verdict(1e-5), Some(false));
    assert_eq!(on.verdict(1e-5), Some(true));
    assert!(r.closure.unwrap() < l.stroke.unwrap() && l.stroke.unwrap() < r.first_return.unwrap());
    assert!(on.left_cannot_close(1e-5) && off.left_cannot_close(1e-5));
    assert_eq!(on.right_prefix(&off).unwrap(), 4097);
    assert_eq!(on.posts.hands[1], off.posts.hands[1]);
    assert!((l.sent - on.posts.account.terminated).abs() < 1e-12);
    assert!(l.closure.is_none() && l.held == l.caught);
    assert!(on.posts.at_stroke[0].unwrap().spring_work() > 1e-5);
    for k in ["mute", "mute-locked", "light-held"] {
        let r = get(k, 1.);
        assert_eq!(r.posts.hands[0].stroke, None);
        assert_eq!(r.posts.hands[1].closure.is_some(), k == "light-held");
    }
    assert!(!get("light-travel", 1.).left_cannot_close(1e-5));
    let stuck = get("lighter", 1.);
    assert_eq!(stuck.verdict(1e-5), Some(false));
    assert!(stuck.posts.hands[0].local.shaft + stuck.available() < STROKE - 1e-4);
    assert!(stuck.posts.hands[1].closure.is_some());
    assert!(stuck.verdict(0.).is_none());
    assert!(experiment("light", 1.01, 128).is_err());
}
