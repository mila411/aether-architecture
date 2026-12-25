#![forbid(unsafe_code)]
use aether_riffle::four::Ratio;
use aether_riffle::shell::{
    census, lamp, Frame,
    Layout::{self, Flight, Pause},
    A, DARK,
};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn complete_loss_of_the_signed_census_still_allows_a_return() {
    let row = Flight.distribute(DARK);
    assert_eq!(Flight.distribute(A), BTreeMap::from([(DARK, 1)]));
    assert_eq!(Flight.distribute(A.inverted()), Flight.distribute(A));
    assert_eq!(DARK.weight(), 38416);
    assert_eq!((row[&DARK], row[&A], row[&A.inverted()]), (5234, 1, 1));
    assert_eq!(Flight.branch(DARK, 2561), Ok(A));
    assert_eq!(Flight.branch(DARK, 35854), Ok(A.inverted()));
    assert!(Flight.branch(DARK, 38416).is_err());
    let mut assigned = BTreeMap::new();
    for i in 0..38416 {
        *assigned.entry(Flight.branch(DARK, i).unwrap()).or_default() += 1;
    }
    assert_eq!(assigned, row);
    for bad in ["8890", "8888", "bbb0", "8080 ", "44", "１"] {
        assert!(bad.parse::<Frame>().is_err())
    }
    for v in [1, 9, -9, i8::MIN] {
        assert!(lamp(v).is_err())
    }
}

fn verify(layout: Layout) -> Vec<(usize, u128)> {
    let graph = layout.graph();
    let mut left: BTreeSet<_> = graph.keys().copied().collect();
    let mut classes = vec![];
    while let Some(seed) = left.pop_first() {
        let mut todo = vec![seed];
        let (mut n, mut weight, mut loops) = (0, 0, 0);
        while let Some(s) = todo.pop() {
            n += 1;
            weight += u128::from(s.weight());
            let [a, b, c, d] = s.lit().map(usize::from);
            assert_eq!((a + c) % 2, (b + d) % 2);
            assert_eq!(s.sector(), s.inverted().sector());
            if s.sector() == 1 {
                assert_eq!((a + c, b + d), (1, 1));
                assert!(s.brightness() >= 8);
            }
            assert!(s.brightness() <= 288);
            loops += usize::from(graph[&s].contains_key(&s));
            for (t, k) in &graph[&s] {
                assert_eq!(graph[t][&s], *k);
                if layout == Flight {
                    assert_eq!(s.sector(), t.sector())
                }
                if left.remove(t) {
                    todo.push(*t)
                }
            }
        }
        assert!(loops > 0);
        classes.push((n, weight));
    }
    classes
}

#[test]
fn one_local_pause_removes_the_global_obstruction() {
    assert_eq!(verify(Flight), [(249, 950854), (240, 950784)]);
    assert_eq!(verify(Pause), [(489, 1901638)]);
    assert_eq!(census(4, false), Ok([249, 240]));
    assert_eq!(census(4, true), Ok([950854, 950784]));
    let crossing: u32 = Pause
        .distribute(DARK)
        .iter()
        .filter(|(s, _)| s.sector() == 1)
        .map(|(_, w)| w)
        .sum();
    assert_eq!(crossing, 19200);
    assert!(!Pause.distribute(DARK).contains_key(&A));
    assert!(census(21, true).is_err());
}

#[test]
fn no_fast_alias_is_needed_for_first_light() {
    for n in 4..=20 {
        let (p, total) = Flight.point(n).unwrap();
        let mut k = 0;
        for (&v, &w) in &p {
            assert_eq!(p[&-v], w);
            k += u128::from(v.unsigned_abs()).pow(2) * u128::from(w);
        }
        assert_eq!(p.values().sum::<u32>(), total);
        let (num, den) = if n == 4 { (5, 2744) } else { (10, 784) };
        assert_eq!(Ratio::new(k, 72 * u128::from(total)), Ratio(num, 63));
        assert_eq!(Ratio::new(p[&8] as u128, u128::from(total)), Ratio(9, den));
        let classes = census(n, true).unwrap();
        assert!(classes.into_iter().all(|c| c > 0));
    }
}

#[test]
fn misaligned_heads_can_each_see_their_turn_or_both_miss_it() {
    let s = Frame::new([5, 3, 4, 4]).unwrap();
    let t = Flight.branch(s, 0).unwrap();
    assert_eq!(t, Frame::new([4, 3, 5, 4]).unwrap());
    assert_eq!(Flight.branch(t, 58), Ok(s));
    assert_eq!((s.lit()[0], s.lit()[2]), (true, false));
    assert_eq!((t.lit()[0], t.lit()[2]), (false, true));
    assert!(s.lit()[0] && t.lit()[2]);
    assert!(!t.lit()[0] && !s.lit()[2]);
}
