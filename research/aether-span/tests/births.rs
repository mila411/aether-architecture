#![forbid(unsafe_code)]
use aether_span::{bench::*, field::*, readout::*, twins::*};
#[test]
fn one_origin_no_islands_and_two_later_readings() {
    let s = holdout()[71];
    let w = s.world();
    assert_eq!(islands(&w.pair.rule).count, 0);
    assert_eq!(islands(&w.pair.eye).count, 0);
    let result = survey(s);
    let v = &result.visits;
    assert_eq!(v.len(), 6);
    assert_eq!(v[4].longest, 32);
    assert_eq!(v[5].longest, 73);
    for k in [4, 5] {
        let actual = v[k].physical.unwrap();
        let prior = v[k - 1].physical.unwrap();
        let i = v[k].contact.input;
        assert_ne!(i.trace, v[k - 1].contact.input.now);
        assert_eq!(i.decision(), Some(prior.changes(actual)));
        assert!(matches!(i.trace.unwrap().read(),Reading::Present(p) if p.close(prior)));
        assert!(matches!(i.now.unwrap().read(),Reading::Present(p) if p.close(actual)));
    }
    assert!(result.heat > 0. && result.heat < result.paid);
    assert!(result.drift / result.start < 0.001);
}

#[test]
fn make_the_partner_late_without_changing_the_present_reader() {
    let s = holdout()[71];
    let mut pair = s.paired(s, true, false, false);
    for _ in 0..FORK {
        pair.advance();
    }
    let mut late = pair.clone();
    late.turn_other();
    assert_eq!(pair.energy(), late.energy());
    assert!(pair.clear() && late.clear());
    for step in FORK + 1..=1032 {
        let a = pair.advance();
        let b = late.advance();
        if step == 966 {
            assert_eq!((a.len(), b.len()), (2, 1));
            assert_eq!(a[0].contact.input, b[0].contact.input);
            assert_eq!(b[0].contact.input.reply(), "+-");
            assert_eq!(a[0].site.abs_diff(a[1].site), 58);
            assert_eq!(islands(late.eyes()[1]).count, 0);
        } else if step == 1032 {
            assert_eq!(b[0].end, 1);
        } else {
            assert!(a.is_empty() && b.is_empty());
        }
    }
}

#[test]
fn distinct_geometries_at_the_same_kinetic_cost() {
    let h = history(false);
    let a = fork(&h, 0, 1);
    let b = fork(&h, 1, 1);
    for j in 0..a.pair.rule.sites.len() {
        assert_eq!(a.pair.rule.energy_at(j), b.pair.rule.energy_at(j))
    }
    let (x, one) = twin_inputs(&h, 0);
    let (y, two) = twin_inputs(&h, 1);
    assert_eq!(x, y);
    assert_eq!(h.prior.changes(one), [Change::Larger, Change::Level]);
    assert_eq!(h.prior.changes(two), [Change::Level, Change::Smaller]);
}
#[test]
fn early_tail_of_a_rate_impulse_respects_the_discrete_stencil() {
    let mut a = Line::new(12, 64., false);
    a.sites[12].p = 1.;
    for step in 1..=9 {
        a.step(1. / 32.);
        assert_eq!(a.sites[12 + step].q, 0.);
        assert!(a.sites[12 + step].p > 0.);
        assert_eq!(a.sites[12 + step + 1], Motion::default());
    }
}
