#![forbid(unsafe_code)]
use aether_landfall::{energy, peak_bound, Draw, Material, Pool, NORMAL};

fn close(x: f64, y: f64) {
    assert!((x - y).abs() < 2e-12 * (1.0 + x.abs()), "{x} vs {y}");
}

#[test]
fn one_turn_then_sixteen_exits() {
    let e = NORMAL.meet([-1.5, 1., 1., 1.]);
    assert_eq!(e.bodies(), 1);
    assert_eq!(e.strokes(), [1, 0, 0, 0]);
    assert_eq!(e.light(), [2., -0.25, -0.25, -0.25]);
    assert_eq!(e.work(), 17. / 16.);
    let fan = |x| {
        let out = NORMAL.meet([x, 0., 0., 0.]);
        assert_eq!(out.acts(), 0);
        out.light()
    };
    let split = fan(e.light()[0]);
    let spread = split.map(fan);
    for x in spread.into_iter().flatten() {
        assert_eq!(x.abs(), 0.5);
    }
    let focused: [_; 4] = std::array::from_fn(|col| {
        let out = NORMAL.meet(spread.map(|row| row[col]));
        assert_eq!(out.acts(), 0);
        assert_eq!(&out.light()[1..], &[0.; 3]);
        out.light()[0]
    });
    assert_eq!(split, focused);
    assert_eq!(e, NORMAL.meet([-1.5, focused[1], focused[2], focused[3]]));
    assert_eq!(NORMAL.meet([0., 1., 1., 1.]).bodies(), 0);
    assert_eq!(NORMAL.meet([0., 1., 1., 1.]).acts(), 1);
    assert_eq!(NORMAL.meet([-1.5, 0., 0., 0.]).acts(), 0);
}

#[test]
fn reflection_and_payment_have_separate_accounts() {
    let passive = Material::new(17. / 16., 0.);
    let mut draw = Draw::new(1);
    for _ in 0..2048 {
        let x = [(); 4].map(|_| (draw.below(4097) as f64 - 2048.) / 1234.);
        let y = passive.meet(x);
        assert_eq!(y.work(), 0.);
        close(x.iter().sum(), y.light().iter().sum());
        close(energy(&x), energy(&y.light()));
        for (a, b) in passive.meet(y.light()).light().into_iter().zip(x) {
            close(a, b);
        }
        let e = NORMAL.meet(x);
        close(energy(&x), e.work() + energy(&e.light()));
        let neg = NORMAL.meet(x.map(|v| -v));
        let mut p = [0, 1, 2, 3];
        draw.shuffle(&mut p);
        let relabel = NORMAL.meet(p.map(|i| x[i]));
        for (j, k) in p.into_iter().enumerate() {
            assert_eq!(e.0[k], relabel.0[j]);
            assert_eq!(neg.0[j].turns, -e.0[j].turns);
            assert_eq!(neg.0[j].light, -e.0[j].light);
        }
    }
}

#[test]
fn crest_is_inclusive_and_payment_can_prevent_a_turn() {
    let pin = Material::new(1., 1.);
    let e = pin.meet([1.; 4]);
    assert_eq!(e.acts(), 4);
    assert_eq!(e.light(), [0.; 4]);
    assert_eq!(e.0[0].turns, 0.5);
    assert_eq!(NORMAL.meet([2.; 4]).bodies(), 0);
    assert_eq!(Material::new(17. / 16., 0.).meet([2.125; 4]).bodies(), 4);
    assert_eq!(NORMAL.meet([2.125; 4]).bodies(), 0);
}

#[test]
fn arbitrary_transport_slot_names_drop_out() {
    let mut light = vec![0., 1., -1., 0.3, -1.5, 0.6, -0.8, 0.35];
    let mut a = Pool::new(light.clone());
    Draw::new(42).shuffle(&mut light);
    let mut b = Pool::new(light);
    let mut draw = Draw::new(8);
    let initial = a.energy();
    let mut work = 0.;
    for _ in 0..512 {
        let ranks = draw.four(a.light().len());
        let event = a.collide(NORMAL, ranks);
        b.collide(NORMAL, [ranks[2], ranks[0], ranks[3], ranks[1]]);
        assert_eq!(a, b);
        work += event.work();
        close(initial, work + a.energy());
    }
    let mut even = Pool::new(vec![0.4; 7]);
    even.admit(1.);
    close(peak_bound(even.light()), 1.);
    for _ in 0..512 {
        assert_eq!(even.stir(NORMAL, &mut draw).acts(), 0);
    }
}

#[should_panic]
#[test]
fn a_meeting_cannot_spend_a_front_twice() {
    Pool::new(vec![1.; 5]).collide(NORMAL, [0, 0, 2, 3]);
}

#[test]
fn a_paid_report_costs_the_next_neighbourhood() {
    let x = [-1.5, 1., 1., 1.];
    for units in 0..=64 {
        let fee = f64::from(units) / 64.;
        let law = NORMAL.with_report(fee);
        let first = law.meet(x);
        close(energy(&x), energy(&first.light()) + first.work());
        assert_eq!(first.0[0].report, fee);
        assert_eq!(first.0[0].completion(), i8::from(units > 0));
        let a = first.light()[0] / 2.;
        let next = law.meet([-1.5, a, a, a]);
        assert_eq!(next.0[0].stroke(), 1);
        assert_eq!(next.0[0].revolved(), units <= 17);
        assert_eq!(next.0[0].completion(), i8::from((1..=17).contains(&units)));
    }
}
