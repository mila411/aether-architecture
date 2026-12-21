use aether_wake::{
    guide::FLIGHT,
    history::{bench::*, *},
    *,
};
fn future_of(b: Worker) -> Future {
    future(b, Law::default(), false, JOB_PRICE, |_, _, _, _| {})
}

#[test]
fn exact_measurement_requires_spending_actual_motion() {
    let mut a = Worker::new();
    let before = a.motion.energy();
    let rejected = a.offer(Entry { key: 0, value: 1 }, 10.);
    assert_eq!(rejected.action, Effect::Empty);
    assert!(a.book.entries().is_empty());
    assert!((a.motion.energy() - before * (1. - JOB_TAP)).abs() < 1e-12);
    a.check();
    let mut dark = Worker::new();
    dark.motion = Line::still();
    assert_eq!(dark.emit(1, 0), NOTHING);
    assert_eq!(
        dark.offer(Entry { key: 0, value: 1 }, JOB_PRICE).action,
        Effect::Empty
    );
    assert_eq!(
        dark.receive(
            [1; N],
            true,
            Eye {
                coupling: 0.,
                ..Eye::default()
            }
        )
        .symbol,
        0
    );
}

#[test]
fn all_pair_deletions_and_repeated_signs_are_rejected() {
    let a = old(histories()[0]);
    let frame = a.book.encode().unwrap();
    for i in 0..FRAME {
        for x in [0, -frame[i]] {
            let mut test = frame;
            test[i] = x;
            assert!(Ledger::read(test).is_none());
        }
    }
}

#[test]
fn thirty_two_wavefronts_recover_order_and_opaque_values() {
    let mut books = std::collections::BTreeSet::new();
    for row in histories() {
        let mut sender = old(row);
        let word = sender.book.encode().unwrap();
        assert!(books.insert(word));
        let beam = broadcast(&mut sender, 0, FRAME);
        assert_eq!(sender.observed.sent, BEAM * FRAME as f64);
        assert_eq!(beam[..FLIGHT], [NOTHING; FLIGHT]);
        let mut b = read(&beam, Eye::default(), |_, _, _| {});
        assert_eq!(b.book, sender.book);
        assert_eq!(b.observed.incident, sender.observed.sent);
        let e = b.book.entries()[1];
        let prior = b.motion.energy();
        let r = b.offer(
            Entry {
                key: e.key,
                value: 7,
            },
            JOB_PRICE,
        );
        assert_eq!(
            (r.action, r.position, r.value),
            (Effect::Cached, 2, e.value)
        );
        assert!(b.motion.energy() < prior);
        let next = b.offer(Entry { key: 9, value: 3 }, JOB_PRICE);
        assert_eq!((next.action, next.position), (Effect::New, 4));
        b.check();
    }
    assert_eq!(books.len(), 48);
}

#[test]
fn erase_the_application_audit_and_only_the_answer_can_change() {
    let a = old(histories()[0]);
    let light = broadcast(&mut a.clone(), LAST, FRAME);
    let b = read(&light, Eye::default(), |_, _, _| {});
    let mut c = b.clone();
    c.book = Ledger::default();
    c.observed = Observed::default();
    let mut b = b;
    for key in 0..100 {
        for x in [&mut b, &mut c] {
            x.advance(Law::default());
            x.offer(Entry { key, value: 0 }, JOB_PRICE);
        }
        assert_eq!(b.motion, c.motion);
    }
    assert_ne!(b.book, c.book);
}

#[test]
fn the_same_history_can_leave_different_futures() {
    let mut sender = old(histories()[0]);
    let one = broadcast(&mut sender.clone(), 0, FRAME);
    let two = broadcast(&mut sender, LAST, FRAME);
    for (u, v) in one.iter().zip(two.iter()) {
        assert_eq!(u[0], v[0]);
        assert_eq!(u.map(i8::abs), v.map(i8::abs));
    }
    let a = read(&one, Eye::default(), |_, _, _| {});
    let b = read(&two, Eye::default(), |_, _, _| {});
    assert_eq!(a.book, b.book);
    assert_eq!(future_of(a).fresh, 92);
    assert_eq!(future_of(b).fresh, 33);
}
