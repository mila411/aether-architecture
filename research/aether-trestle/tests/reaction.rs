#![forbid(unsafe_code)]
use aether_trestle::{
    bench::{other, preset, sign, Filter, Reading, Trial, Window, MARK},
    bound::{compare, hull, quiet_margin},
    Site,
};
const V: f64 = 5.769742740925417e-4;
fn trial(case: &str) -> Trial {
    preset(case, 4, V).unwrap()
}

#[test]
fn a_relative_retreat_can_move_the_hand_forward() {
    let t = trial("cut");
    let mut b = Site::default();
    let mut feet = vec![];
    let (w, r) = t
        .record(|i, w, x| {
            let [_, now, c] = w.sites();
            if (727..=775).contains(&i) {
                assert_eq!(x.incoming[1], [0.; 3]);
                assert!(now.y[0] < b.y[0] && now.gap() > 3.36 * MARK);
                assert_eq!(now.gap() > b.gap(), i <= 766);
                assert!(now.v[2] > now.v[0] && now.v[0] > 0.);
            }
            if i <= 2720 {
                assert_eq!(c, Site::default())
            }
            assert_eq!(x.incoming[2][0], 0.);
            feet.push(x.sent);
            if i > 2048 {
                assert_eq!(x.incoming[2][2], feet[i - 2049])
            }
            b = now;
        })
        .unwrap();
    assert!(!w.attached() && !w.fed());
    assert_eq!(r.dates, [673, 2721, 673, 2721, 0]);
    assert_eq!(
        (r.read[1].first, r.win.peak, r.win.blank, r.read[1].entries),
        (694, 726, 775, 1)
    );
    assert_eq!(r.read[2].first, 2795);
    assert!(r.read[2].first - 2048 < r.win.blank);
    assert_eq!(r.read[2].blank, 0);
    assert!(r.end[2].y[0] < -1.6 * MARK && r.end[2].gap() < -MARK);
    assert!(r.balance()[0].abs() < 1e-18 && r.balance()[1].abs() < 1e-16)
}
#[test]
fn matched_load_controls_change_what_is_left_at_c() {
    let mut starts = Vec::new();
    for (n, mark, gap) in [
        ("cut", -1, -1),
        ("only", -1, 0),
        ("omit", 0, 0),
        ("flip", 1, 0),
        ("reverse", 1, 1),
        ("split", 0, 0),
        ("absent", -1, -1),
        ("direct", 0, 0),
        ("balanced", -1, -1),
    ] {
        let t = trial(n);
        let (w, r) = t
            .record(|i, w, _| {
                if i < 4769 {
                    if n == "cut" {
                        starts.push(w.sites()[1])
                    }
                    if ["only", "omit", "flip"].contains(&n) {
                        assert_eq!(w.sites()[1], starts[i - 1])
                    }
                }
            })
            .unwrap();
        let c = r.end[2];
        assert_eq!((sign(c.y[0]), sign(c.gap())), (mark, gap));
        if n == "only" {
            assert!(quiet_margin(&w).unwrap() > 0.);
            assert_eq!(r.dates[3], 727 + 2048);
        }
        if n == "omit" {
            assert!(r.read[2].first == 0 && r.bills[3] > 0.)
        }
        if n == "flip" {
            assert_eq!(r.bills[3], 0.);
            assert_ne!(r.bills[4], 0.)
        }
        if n == "balanced" {
            assert_eq!(r.initial[1], 0.)
        }
    }
}

#[test]
fn independent_of_a_common_drift_across_the_switches() {
    let a = trial("cut");
    let mut b = a;
    let u = -1. / 1024.;
    b.launch.drift = u;
    let mut w = a.world().unwrap();
    let mut z = b.world().unwrap();
    for i in 1..=8192 {
        let e = a.advance(&mut w, i).unwrap();
        let f = b.advance(&mut z, i).unwrap();
        assert!((e.dry() - f.dry()).abs() < 1e-20 && (e.slip() - f.slip()).abs() < 1e-20);
        for (x, y) in w.sites().into_iter().zip(z.sites()) {
            for j in 0..2 {
                assert!((x.y[j] - y.y[j]).abs() < 1e-15);
                assert_eq!(sign(x.y[j]), sign(y.y[j]));
            }
            assert!((y.v[2] - x.v[2] - u).abs() < 1e-15)
        }
    }
}
#[test]
fn the_return_cannot_reach_its_author_before_three_flights() {
    let t = trial("round");
    assert!(t.layout.direct.is_none() && t.lift == 0 && t.release == 0);
    let m = trial("no_return");
    let mut a = t.world().unwrap();
    let mut b = m.world().unwrap();
    let (mut g, mut h) = (Reading::default(), Reading::default());
    for i in 1..=16384 {
        let f = t.advance(&mut a, i).unwrap();
        let j = m.advance(&mut b, i).unwrap();
        if i < 4769 {
            assert_eq!(a.sites()[1], b.sites()[1])
        }
        if i == 4769 {
            assert_ne!(a.sites()[1], b.sites()[1])
        }
        if i < 6817 {
            assert_eq!(a.sites()[2], b.sites()[2])
        }
        if i == 6817 {
            assert_ne!(f.incoming[2], j.incoming[2])
        }
        g.see(i, other(a.sites()[2]));
        h.see(i, other(b.sites()[2]));
    }
    assert_eq!((g.first, g.blank, h.first), (6893, 0, 0));
    assert!(h.low > -MARK && h.low < -0.96 * MARK);
    for (n, expected) in [
        ("two_lines", 0),
        ("quiet_line", -1),
        ("opposite", 1),
        ("no_retreat", 0),
        ("bridge", 0),
    ] {
        let (_, r) = trial(n).record(|_, _, _| {}).unwrap();
        assert_eq!(sign(r.end[2].gap()), expected);
    }
}
#[test]
fn no_inputs_and_no_active_filters() {
    let mut t = trial("zero");
    t.feedback = Filter::Invert(Window {
        peak: 0,
        blank: 1234,
    });
    let (mut w, r) = t.record(|_, _, _| {}).unwrap();
    assert_eq!(r.final_totals, [0.; 2]);
    for p in [-1.001, 1.01, f64::NAN, f64::INFINITY] {
        assert!(w.intercept_return(1., 1., p).is_err());
        assert!(w.intercept_return(p, 1., 1.).is_err());
        assert!(w.intercept_return(1., p, 1.).is_err());
    }
    assert_eq!(w.totals(), [0.; 2]);
    assert!(preset("no_retreat", 4, 0.).is_err());
    assert!(preset("round", usize::MAX, V).is_err());
}
#[test]
fn moving_equilibrium_and_a_closed_velocity_box() {
    let mut t = trial("cut");
    t.duration = 704;
    let (mut w, _) = t.record(|_, _, _| {}).unwrap();
    assert!(hull(&w).unwrap().holds());
    let base = w.sites();
    let d = compare(&w).unwrap();
    let mut last = w.difference(d.z, d.u).unwrap();
    for i in 1..=16 * t.rate() {
        w.step().unwrap();
        for (s, prior) in w.sites()[1..].iter().zip(&base[1..]) {
            assert_eq!(s.y, prior.y);
        }
        if i % 256 == 0 {
            let now = w.difference(d.z, d.u).unwrap();
            assert!(now <= last + 1e-23);
            last = now
        }
    }
    assert_ne!(base[2].origin, w.sites()[2].origin);
}
