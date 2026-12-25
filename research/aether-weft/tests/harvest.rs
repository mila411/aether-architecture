use aether_weft::{
    evidence::initial,
    harvest::{first, read, Sweep},
    Ring, A,
};

#[test]
fn every_nonempty_static_set_receives_one_and_the_mobile_field_retains_its_place() {
    let mut n = 0;
    let mut totals = [0; 4];
    let mut slots = [0; 7];
    for s in initial(7).unwrap() {
        let word: String = s
            .sites()
            .iter()
            .map(|c| if c.mobile() == A { 'a' } else { 'b' })
            .collect();
        totals[Sweep::new(&word, "1111111").unwrap().hits.len()] += 1;
        if (0..7).any(|k| s.shifted(k) == s.reflected()) {
            continue;
        }
        for mask in 1..128 {
            let mask = format!("{mask:07b}");
            let r = Sweep::new(&word, &mask).unwrap();
            let (t, i) = first(&word, &mask).unwrap().unwrap();
            assert_eq!(r.hits, [(t, i)]);
            assert_eq!(t % 3, 1);
            slots[t / 3] += 1;
            assert_eq!(r.period, 1);
            assert_eq!(r.final_light[i], 3);
            assert_eq!(read(&r.final_light).unwrap().residue, i);
            n += 1;
        }
    }
    assert_eq!(n, 3556);
    assert_eq!(slots, [1792, 896, 448, 224, 112, 56, 28]);
    assert_eq!(totals, [16, 70, 28, 14]);
}
#[test]
fn observe_a_peak_and_refuse_one() {
    let word = "aaabbab";
    assert_eq!(Sweep::new(word, "1111111").unwrap().hits, [(1, 5)]);
    assert_eq!(Sweep::new(word, "1111101").unwrap().hits, [(4, 6)]);
    assert_eq!(Sweep::new(word, "0000000").unwrap().hits, []);
    assert!(first("abababa", "1111111").is_err());
    assert!(read(&[0, 0, -1, 1]).is_err());
    assert!(Ring::take(word, "..").is_err());
}
#[test]
fn even_a_late_installation_cannot_see_another_plus_four_in_the_tested_family() {
    let start = Ring::take("aaabbab", "1111111").unwrap();
    assert!(start.inverted().is_err());
    let p = start.orbit(100).unwrap();
    assert!(p.states()[2..].iter().all(|s| !s.light().contains(&4)));
}
