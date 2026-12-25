use aether_weft::{
    evidence::Lab,
    gaps::{Memory, Onset, Record},
};
use std::collections::BTreeSet;

// Exhaust the relation between the small reader and the full set of
// still possible closed worlds. Any finite delay is permitted at each
// observation, including the first. Every symbol is tried at every row.
#[test]
fn quotient_preserves_every_signed_subsequence() {
    let lab = Lab::new(4).unwrap();
    let levels = lab
        .frames()
        .iter()
        .map(|r| r.light()[0])
        .collect::<Vec<_>>();
    for rule in [Record::Level, Record::Rise] {
        let mut work = vec![(Memory::Empty, (0..16).collect::<BTreeSet<usize>>())];
        let mut seen = BTreeSet::new();
        while let Some((reader, hypotheses)) = work.pop() {
            if !seen.insert((reader, hypotheses.clone())) {
                continue;
            }
            assert_eq!(reader == Memory::Excluded, hypotheses.is_empty());
            for value in [-4, -2, 0, 2, 4] {
                if rule == Record::Rise && value == 0 {
                    continue;
                }
                let mut next = BTreeSet::new();
                let mut visited = BTreeSet::new();
                for &source in &hypotheses {
                    let mut i = source;
                    while visited.insert(i) {
                        let j = lab.closed(i);
                        if levels[j] == value && (rule == Record::Level || levels[i] == 0) {
                            next.insert(j);
                        }
                        i = j
                    }
                }
                work.push((reader.hear(rule, value).unwrap(), next))
            }
        }
    }
}

#[test]
fn only_actual_darkness_rearms_an_onset() {
    let mut head = Onset::default();
    let record = [0, 2, 2, -4, -2, 0, 0, -4, 0, 4];
    let sight = record
        .into_iter()
        .filter_map(|x| head.sample(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(sight, [2, -4, 4]);
    assert!(head.sample(i32::MIN).is_err());
    assert!(head.sample(4).unwrap().is_none());
    assert!(Memory::Empty.hear(Record::Rise, 0).is_err());
    assert!(Memory::Empty.hear(Record::Level, 1).is_err())
}
