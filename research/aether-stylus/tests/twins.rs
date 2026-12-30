#![forbid(unsafe_code)]
use aether_stylus::{
    bench::{band, MARK},
    twins::{compare, deficit, trial, DURATION},
};
#[test]
fn the_second_record_can_change_after_both_displays_went_blank() {
    for q in [2, 4, 8, 16] {
        let t = compare("listen", "normal", q, |_, _, _| {}).unwrap();
        let [a, b] = t.read;
        assert_eq!((a.d.now, b.d.now, a.x.now, b.x.now), (-1, 0, 0, 1));
        assert!(a.held > 0 && b.held > 0);
        assert!(b.first == 0 && b.end.y[0] == 1.125 * MARK && b.d.peak() == 0.);
        assert!(t.old_until < 1e-17 && a.first > a.g.loss && a.g.loss > a.x.loss);
        assert!(a.d.first > a.open && a.next == 0);
        assert_eq!((t.old_signs, t.difference), (0, 0));
        assert!(t.max_gap > 0.01 * MARK);
        if q == 4 {
            assert_eq!(
                (a.x.loss, a.g.loss, a.first, a.open, a.d.first),
                (15, 175, 189, 271, 461)
            )
        }
        let free = compare("listen", "free", q, |_, _, _| {}).unwrap();
        assert!(free.old_full < 1e-17 && free.first_distinct == 0)
    }
}
#[test]
fn an_equal_arm_lever_exposes_only_the_sign_under_exchange() {
    let t = compare("near", "centre", 4, |_, s, _| {
        assert!((s[0].gap() - s[1].gap()).abs() < 1e-17);
        assert!((s[0].y[2] + s[1].y[2]).abs() < 1e-17);
    })
    .unwrap();
    assert!(t.read[0].first > 0);
    assert_eq!(t.difference, 0)
}
#[test]
fn a_missing_stop_can_still_leave_a_mark_through_inertia() {
    let t = compare("drift", "free", 4, |_, _, _| {}).unwrap();
    let [a, b] = t.read;
    assert_eq!((a.first, b.first, a.d.now, b.d.now), (0, 0, 1, -1));
    assert!(t
        .read
        .iter()
        .all(|w| w.held > 0 && w.push == 0. && w.dry[2] > 0.))
}
#[test]
fn returning_the_same_motion_can_restore_either_reading() {
    for (name, x, g) in [("near", 1, 1), ("far", 0, 1), ("give", 1, 1)] {
        let mut path = Vec::new();
        let t = compare(name, "normal", 4, |_, s, _| path.push(s[0])).unwrap();
        let a = t.read[0];
        let mut first = 0;
        let control = compare(name, "open", 4, |i, s, _| {
            if first == 0 && path.get(i) != Some(&s[0]) {
                first = i
            }
        })
        .unwrap()
        .read[0];
        assert!(a.x.loss < a.first && a.open < a.next && a.next == first);
        assert!(a.held > 0 && control.held > 0);
        assert_eq!((a.x.now, a.g.now, control.x.now), (x, g, 0));
        if name == "far" {
            assert_eq!(
                (a.x.again, a.g.loss, a.g.again, control.g.now),
                (0, 175, 416, 0)
            )
        } else {
            let m = trial(name, "normal", 4).unwrap().0.instrument();
            let s = path[a.next - 1];
            assert!(deficit(m, &s).unwrap() > 0. && m.reader.compression(&s) == 0.);
            assert!(a.x.again > first && control.x.again == 0);
        }
    }
}
#[test]
fn three_blank_signs_can_hide_the_next_operation() {
    let (j, _, _) = trial("give", "normal", 4).unwrap();
    let m = j.instrument();
    let t = compare("give", "normal", 4, |i, s, _| {
        if (273..377).contains(&i) {
            assert_eq!([s[0].y[0], s[0].gap(), s[0].y[2]].map(band), [0; 3])
        }
        if i == 343 {
            assert!(m.store(&s[0]) > 5. * MARK * MARK)
        }
    })
    .unwrap();
    let a = t.read[0];
    assert_eq!(
        (a.d.first, a.d.loss, a.next, a.g.again, a.x.again),
        (168, 273, 344, 377, 486)
    );
    assert!(a.low_before < 0. && a.held < 256 * DURATION && a.d.now == 0)
}

#[test]
fn the_first_extremum_keeps_its_sign_on_a_tie() {
    for initial in [-0.0_f64, 0.0_f64] {
        let mut t = aether_stylus::bench::Track::default();
        t.see(0, initial);
        t.see(1, -initial);
        assert_eq!([t.high.to_bits(), t.low.to_bits()], [initial.to_bits(); 2]);
    }
}
