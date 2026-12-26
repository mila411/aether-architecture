#![forbid(unsafe_code)]
use aether_reed::{
    contact::{Return, Rule},
    Bench,
};

#[test]
fn a_later_release_moves_light_already_between_the_hands() {
    for n in [128, 256] {
        let run = |outlet| {
            Bench {
                n,
                ..Bench::soft(0.0083, Rule::Energy, outlet)
            }
            .run()
            .unwrap()
        };
        let a = run(Return::Hold);
        let b = run(Return::Witness);
        let mark = a.catches[0].own.unwrap();
        let close = b.catches[1].closed.unwrap();
        assert_eq!(b.catches[0].own, Some(mark));
        assert_eq!(a.catches[1].closed, Some(close));
        assert!(mark < close && close + 0.375 < mark + 0.625);
        let t = a.post.crossing[0].unwrap();
        let u = b.post.crossing[0].unwrap();
        assert!(t.fold > close && u.there - t.there > 0.05);
        assert!((u.there - t.there - (u.extension - t.extension)).abs() < 1e-12);
        assert!(a.catches[1].held > 0.17 && b.catches[1].held < 1e-6);
        for i in 0..2 {
            let k = (close * n as f64) as usize;
            assert_eq!(a.log[i][..k], b.log[i][..k]);
        }
    }
}

#[test]
fn a_false_receipt_can_finance_its_own_evidence() {
    for n in [128, 256] {
        let run = |rule, outlet| {
            Bench {
                n,
                ..Bench::soft(0.0095, rule, outlet)
            }
            .run()
            .unwrap()
        };
        let plain = run(Rule::Energy, Return::Witness);
        let low = run(Rule::Energy, Return::Shaft(0.003));
        let high = run(Rule::Energy, Return::Shaft(0.005));
        let full = run(Rule::Energy, Return::Shaft(1.));
        let honest = run(Rule::Travel, Return::Shaft(1.));
        let early = plain.catches[1].closed.unwrap();
        let charge = plain.catches[1].area_at_energy.unwrap();
        assert!((charge - 0.00946243).abs() < 1e-7);
        let bill = plain.post.bills[0];
        assert!(bill.emitted < 0.0095 && bill.absorbed > 0.0095 && bill.exchange < 0.);
        assert!(bill.residual() < 1e-11);
        assert!(full.post.bills.iter().all(|b| b.residual() < 1e-11));
        assert_eq!(full.catches[1].area_at_energy, Some(charge));
        assert_eq!(plain.stroke(0, 1e-5), Some(false));
        assert!(plain.catches[0].paid.is_some() && plain.catches[1].remote.is_none());
        assert!(low.catches[0].own.is_none() && low.stroke(0, 1e-5).is_none());
        assert!(honest.catches[1].closed.is_none() && honest.catches[0].recycled == 0.);
        assert!(honest.catches[0].own.is_none());
        assert!(high.catches[0].own > full.catches[0].own);
        for r in [&high, &full] {
            assert_eq!(r.catches[1].closed, Some(early));
            let s = r.catches[0].own.unwrap();
            let later = r.catches[1].remote.unwrap();
            assert!(early < s && s < later);
            assert!((later - r.post.crossing[0].unwrap().there).abs() < 1e-10);
            assert!(r.catches[0].paid.is_none());
            assert!(r.catches[0].recycled > 0.);
            assert_eq!(r.stroke(0, 1e-5), Some(true));
            assert!(r.residual() < 1e-10);
        }
    }
}

#[test]
fn a_mark_can_also_precede_a_completion_it_did_not_cause() {
    let r = Bench::soft(0.0085, Rule::Energy, Return::Hold)
        .run()
        .unwrap();
    let s = r.catches[0].own.unwrap();
    assert!(r.catches[1].closed.unwrap() + 0.3 < s && s < r.catches[1].remote.unwrap());
    assert_eq!(r.catches[1].held, r.catches[1].caught);
}
