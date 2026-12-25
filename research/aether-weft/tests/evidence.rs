use aether_weft::{
    evidence::{fresh, initial, Eye, Lab, EYES},
    Material::Free,
    Ring, A, B,
};
use std::collections::BTreeMap;
#[test]
fn same_first_arrival_including_hidden_motion() {
    for n in 3..=6 {
        let mut a = BTreeMap::new();
        let mut b = BTreeMap::new();
        for s in initial(n).unwrap() {
            *a.entry(s.step()).or_insert(0u32) += 1 << n;
            for (next, w) in fresh(&s).unwrap() {
                assert_eq!(next.balance(), s.balance());
                *b.entry(next).or_insert(0u32) += w;
            }
        }
        assert_eq!(a, b);
    }
    let known = Ring::uniform(&[A, B, A, B], Free).unwrap();
    assert_eq!(fresh(&known).unwrap()[&known.step()], 1);
}
#[test]
fn the_ceiling_depends_on_the_eye() {
    let lab = Lab::new(4).unwrap();
    assert_eq!(lab.frames().len(), 46);
    let fixed = (0..46).filter(|&i| lab.row(i) == [(i, 16)]).count();
    assert_eq!(fixed, 4);
    for (eye, (num, den)) in EYES
        .into_iter()
        .zip([(7, 8), (7, 8), (7, 8), (305, 384), (249, 320)])
    {
        let forever = lab.forever(eye).unwrap();
        let s = lab.curve(eye, 29).unwrap();
        assert_eq!(s[1].overlap, s[1].total);
        assert!(s[2].accuracy() > 0.5);
        assert!(s
            .windows(2)
            .all(|w| w[1].overlap <= 16 * w[0].overlap && w[1].mimic <= 16 * w[0].mimic));
        assert!(s[29].mimic > 0);
        assert_eq!(
            (2 * forever.total - forever.overlap) * den,
            2 * forever.total * num
        );
        assert!(s[29].accuracy() <= forever.accuracy() + 1e-15);
    }
    assert!(lab.curve(Eye::Field, 31).is_err());
    assert!(Lab::new(3).unwrap().forever(Eye::Point).is_err());
}
#[test]
fn some_words_rule_out_the_closed_source() {
    let lab = Lab::new(4).unwrap();
    let b = lab.observe(&lab.start(), Eye::Point, &[0]).unwrap();
    assert_eq!(b.masses(), (64, 64));
    assert!(lab.observe(&b, Eye::Population, &[0]).is_err());
    assert!(Lab::new(3).unwrap().observe(&b, Eye::Point, &[0]).is_err());
    let c = lab.observe(&b, Eye::Point, &[4]).unwrap();
    let (p, q) = c.masses();
    assert_eq!(p, 0);
    assert!(q > 0);
    assert!(lab.observe(&c, Eye::Point, &[1000]).is_err());
}
