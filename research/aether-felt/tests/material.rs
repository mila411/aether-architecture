#![forbid(unsafe_code)]
use aether_felt::{
    bench::{standard, Cut, Trial, Window, MARK},
    junction,
    setups::{returned, setup},
    source::fresh,
    Felt, State,
};
use aether_witness::bench::History;
const V: f64 = 5.769742740925417e-4;

#[test]
fn an_actual_bare_road_pays_for_the_strike() {
    let (s, p) = fresh(History::Bare).unwrap();
    assert_eq!((s.tick, p), (6654, None));
    assert!((s.speed - V).abs() < 1e-14);
    let t = standard("echo", "main", 4, s.speed).unwrap();
    let w = t.make().unwrap();
    assert_eq!(w.totals(), [0.5 * s.speed * s.speed, s.speed]);
    assert_eq!(w.field_energy(), 0.);
    assert!(t.run().unwrap().end[1].x[0] > MARK);
}
#[test]
fn invalid_preparations_cannot_add_energy() {
    let mut t = standard("hold", "main", 4, V).unwrap();
    assert!(t.make().unwrap().intercept(1.01).is_err());
    assert!(t.make().unwrap().intercept(f64::NAN).is_err());
    assert!(t.tail(512, 1, 0.5).make().is_err());
    assert!(t.tail(0, 0, 0.).make().is_err());
    assert!(t.tail(usize::MAX, 1, 1.).make().is_err());
    assert!(Felt::replay(t.layout, t.rate(), V, &[f64::NAN]).is_err());
    assert!(returned(128, 1.).is_err());
    assert!(standard("echo", "both", 4, V).is_err());
    t.layout.sites[1].mass[1] = 0.;
    assert!(t.make().is_err());
}
#[test]
fn passive_join_returns_the_paid_impulse() {
    for [l, r] in [[8., 8.], [8., 24.], [8., 0.25], [2., 6.75]] {
        for a in [-1., 0., 1.] {
            for b in [-1., 0., 1.] {
                let [x, y] = junction([l, r], [a, b]);
                assert!((a + x - b - y).abs() < 1e-14);
                assert!((l * (a - x) + r * (b - y)).abs() < 1e-14);
                assert!((l * (a * a - x * x) + r * (b * b - y * y)).abs() < 1e-13);
            }
        }
    }
}
#[test]
fn empty_motion_can_hide_a_wave_with_a_real_cost() {
    let t = standard("hold", "tail", 4, V).unwrap();
    let mut w = t.make().unwrap();
    let [energy, p] = w.totals();
    assert!(!w.fixed());
    let mut loss = 0.;
    let mut push = 0.;
    for j in 1..=208 * 4 {
        let z = w.step().unwrap();
        assert_eq!(z.incoming[2] != 0., j > 192 * 4);
        assert_eq!(w.sites(), [State::default(); 3]);
        assert_eq!(z.sent, 0.);
        assert_eq!(z.contact[1].dry + z.numerical(), 0.);
        loss += z.heat();
        push += z.support;
    }
    assert!(w.fixed() && energy > 0.);
    assert!((energy - loss).abs() < 1e-24 && (p - push).abs() < 1e-18)
}
#[test]
fn a_mark_can_survive_because_the_pad_stops_sooner() {
    let trial = |name| standard("hold", name, 4, V).unwrap();
    let run = |name| trial(name).run().unwrap();
    let (a, b) = (run("main"), run("both"));
    assert!(a.fixed > 0 && b.fixed > 0);
    assert_eq!(a.marks[1].leave, 890);
    assert_eq!(b.marks[1].leave, 0);
    assert!(b.marks[1].active < a.marks[1].active);
    assert!(a.end[1].x[0] < MARK && a.end[1] != State::default() && b.end[1].x[0] > MARK);
    // The late packet leaves the hand unchanged and moves the pad.
    let late = run("later");
    assert_eq!(late.end[1].x[0], a.end[1].x[0]);
    assert!(late.end[1].x[1] > a.end[1].x[1]);
    assert!(late.marks[1].active > a.marks[1].active);
    assert!(run("opposite").end[1].x[0] < a.end[1].x[0]);
    let mut x = trial("main").make().unwrap();
    let mut y = trial("both").make().unwrap();
    let mut diff = x.difference_energy(&y).unwrap();
    assert!((diff - b.initial + a.initial).abs() < 1e-22);
    for j in 1..=a.fixed.max(b.fixed) {
        x.step().unwrap();
        y.step().unwrap();
        if j <= 768 {
            assert_eq!(x.sites(), y.sites())
        }
        if j % 16 == 0 || (760..840).contains(&j) {
            let next = x.difference_energy(&y).unwrap();
            assert!(next <= diff + 1e-23);
            let dx = x.sites()[1].x[0] - y.sites()[1].x[0];
            assert!(0.5 * trial("main").layout.sites[1].stiffness() * dx * dx <= next + 1e-23);
            diff = next;
        }
    }
    assert!(x.fixed() && y.fixed());
    let y0 = y.sites();
    assert_eq!(y.step().unwrap().loss(), 0.);
    assert_eq!(y.sites(), y0);
}
#[test]
fn reflected_motion_alone_is_invisible_but_replays_the_retained_mark() {
    let t = standard("echo", "main", 4, V).unwrap();
    let mut main = t.make().unwrap();
    let d = setup("hold").unwrap();
    let mut matched = Trial::new(returned(1, 8.).unwrap(), 4, V).make().unwrap();
    let mut plain = Trial::new(d, 4, V).make().unwrap();
    let mut pulse = vec![];
    let mut states = vec![];
    let mut sent: Vec<f64> = vec![];
    for j in 1..=5120 {
        let z = main.step().unwrap();
        plain.step().unwrap();
        matched.step().unwrap();
        assert_eq!(matched.sites(), plain.sites());
        if j <= 2048 {
            pulse.push(z.incoming[2]);
        }
        if j <= 743 {
            assert_eq!(plain.sites(), main.sites())
        }
        if j > 32 {
            assert!((z.incoming[2] - (31. / 33.) * sent[j - 33]).abs() < 1e-19);
        }
        assert!(z.incoming[2].abs() * 8. < 0.41 * t.layout.sites[1].drag[1]);
        sent.push(z.sent);
        states.push(main.sites()[1]);
    }
    assert!(
        main.fixed()
            && plain.fixed()
            && main.sites()[1].x[0] > MARK
            && plain.sites()[1].x[0] < MARK
    );
    assert_eq!(pulse.iter().position(|a| *a != 0.), Some(743));
    let mut alone = Felt::replay(d, t.rate(), 0., &pulse).unwrap();
    let mut copy = Felt::replay(d, t.rate(), V, &pulse).unwrap();
    for b in states {
        alone.step().unwrap();
        copy.step().unwrap();
        assert_eq!(alone.sites(), [State::default(); 3]);
        assert_eq!(copy.sites()[1], b);
    }
    assert!(alone.fixed());
    assert!(
        Trial::new(returned(2, 0.25).unwrap(), 4, V)
            .run()
            .unwrap()
            .end[1]
            .x[0]
            < MARK
    );
}
#[test]
fn only_the_motions_under_the_falling_mark_are_needed() {
    let t = standard("shed", "main", 4, V).unwrap();
    let r = t.run().unwrap();
    let w = Window::new(t, &r).unwrap();
    assert_eq!((w.peak, w.blank, w.flight), (750, 891, 2048));
    assert!(r.end[1].x[0] < MARK && r.end[2].x[0] > MARK && r.fixed > 0);
    let mut lost = 0.;
    let mut history = Vec::new();
    let no = t
        .observe(
            |j| w.factor(Cut::Omit, j),
            |j, f, z| {
                if w.during(j) {
                    assert_eq!(&z.incoming[1..3], &[0., 0.]);
                    assert!(f.sites()[1].v[0] < 0.);
                    lost += z.removed;
                }
                history.push((z.incoming[3], f.sites()));
            },
        )
        .unwrap();
    assert!(
        lost > 0. && (lost - no.removed).abs() < 1e-23 && no.marks[2].start == 0 && no.fixed > 0
    );
    let mut first = 0;
    t.observe(
        |_| 1.,
        |j, f, z| {
            if j > w.peak + 2 * w.flight {
                return;
            }
            let (a, sites) = history[j - 1];
            if first == 0 && z.incoming[3] != a {
                first = j
            }
            assert_eq!(&f.sites()[..2], &sites[..2]);
            if j <= w.peak + w.flight {
                assert_eq!(f.sites()[2], sites[2])
            }
        },
    )
    .unwrap();
    assert_eq!(first, 2799);
    let run = |c| t.observe(|j| w.factor(c, j), |_, _, _| {}).unwrap();
    let keep = run(Cut::Keep);
    assert!(keep.fixed > 0 && keep.end[2].x[0] > MARK);
    let only = run(Cut::Strict);
    assert!(only.end[2].x[0] > MARK && t.layout.sites[2].holds(only.end[2]));
    assert!(only.first_arrival == first && only.marks[2].start > first);
    for c in [Cut::Before, Cut::After, Cut::None] {
        assert_eq!(run(c).marks[2].start, 0)
    }
}
#[test]
fn two_individually_blank_inputs_write_one_signed_output() {
    for q in [2, 4, 8] {
        let run = |case| standard("pair", case, q, V).unwrap().run().unwrap();
        for case in ["empty", "tail", "main", "opposite", "later"] {
            let r = run(case);
            assert!(r.fixed > 0 && r.marks[2].start == 0);
        }
        let a = run("both");
        let b = run("mirror");
        assert!(a.fixed > 0 && a.marks[1].leave < a.marks[2].start && a.end[2].x[0] > MARK);
        assert!(a.end[1].x[0] < MARK);
        assert_eq!(a.end[2].x[0], -b.end[2].x[0]);
        assert_eq!(a.dry, b.dry);
        assert_eq!(a.final_p, -b.final_p);
    }
}
