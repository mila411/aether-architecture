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

#[test]
fn an_unreleased_spring_cannot_pay_for_the_first_shutter() {
    let x = experiment("mute", 1., 256).unwrap();
    assert!(x.posts.account.springs > 0.17);
    assert!(x.available() > 0.17);
    assert!(x.first_blocked(1e-5));
    assert!(x.left_cannot_close(1e-5));
    assert!(x.reachable(1e-5) < 2e-6);
    assert_eq!(x.verdict(1e-5), Some(false));
    // Insufficient numerical separation must leave the stored work in play.
    for margin in [0., 0.003, f64::NAN] {
        assert!(!x.first_blocked(margin));
        assert_eq!(x.reachable(margin), x.available());
        assert!(x.verdict(margin).is_none());
    }
    let mut travel = x.posts.rig;
    travel.rule = aether_yoke::Rule::Travel;
    // Put the clock back on its soft guide before separating the post.
    travel.slide = Some(aether_yoke::SOFT);
    assert!(!travel.separate(None).unwrap().first_blocked(1e-5));
    let other = experiment("right-muted", 1., 256).unwrap();
    assert!(other.first_blocked(1e-5));
    assert_eq!(other.verdict(1e-5), Some(false));
}

#[test]
fn both_low_inertia_and_low_drag_can_leave_too_little_for_the_stroke() {
    use aether_yoke::isolation::bearing_pair;
    let settings = [0.01, 0.001, 0.0001];
    let mut outcomes = [0; 3];
    for i in settings {
        for d in settings {
            let [off, on] = bearing_pair(i, d, 256).unwrap();
            assert_eq!(off.verdict(1e-5), Some(false));
            assert_eq!(on.right_prefix(&off).unwrap(), 4097);
            let closed = on.posts.hands[1].closure.is_some();
            let earned = on.verdict(1e-5).unwrap();
            assert_eq!(closed, i < 0.01 && d < 0.01);
            assert_eq!(earned, closed && (i == 0.001 || d == 0.001));
            assert_eq!(on.first_blocked(1e-5), !closed);
            if earned {
                assert!(on.posts.at_stroke[0].unwrap().spring_work() > 1e-5);
            }
            outcomes[usize::from(closed) + usize::from(earned)] += 1;
        }
    }
    assert_eq!(outcomes, [5, 1, 3]);
}
