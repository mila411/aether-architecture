#![forbid(unsafe_code)]
use aether_riffle::contact::Encounters;
use aether_riffle::shell::{Frame, A, DARK};
use std::collections::BTreeSet;

#[test]
fn one_contact_uses_only_its_neighbours_and_never_erases_parity() {
    let law = Encounters::default();
    assert!(law.at(DARK, 4).is_err());
    for (seed, n, w) in [
        (DARK, 249, 950854),
        ("5344".parse::<Frame>().unwrap(), 240, 950784),
    ] {
        let mut todo = vec![seed];
        let mut seen = BTreeSet::from([seed]);
        let mut weight = 0;
        while let Some(s) = todo.pop() {
            weight += s.weight();
            for k in 0..4 {
                let row = law.at(s, k).unwrap();
                assert!(row[&s] > 0);
                for (t, m) in row {
                    assert_eq!(t.light()[k], s.light()[k]);
                    assert_eq!(s.sector(), t.sector());
                    assert_eq!(law.at(t, k).unwrap()[&s], m);
                    if seen.insert(t) {
                        todo.push(t)
                    }
                }
            }
        }
        assert_eq!((seen.len(), weight), (n, w));
    }
}

#[test]
fn both_directions_of_a_return_need_at_least_four_contacts() {
    let law = Encounters::default();
    for (start, goal) in [(A, DARK), (DARK, A)] {
        let mut reached = BTreeSet::from([start]);
        for _ in 0..4 {
            assert!(!reached.contains(&goal));
            reached = reached
                .iter()
                .flat_map(|&s| law.row(s).into_keys())
                .collect();
        }
        assert!(reached.contains(&goal));
    }
}
