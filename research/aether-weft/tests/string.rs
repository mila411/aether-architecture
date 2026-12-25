use aether_weft::string::{Echo, StringField};
use std::collections::BTreeMap;
#[test]
fn the_first_half_lap_is_an_exact_independent_law_from_finite_strain() {
    for m in 1..=6 {
        let n = 2 * m + 1;
        let mut h = BTreeMap::new();
        for k in 0..1usize << n {
            let s = StringField::new(
                &(0..n)
                    .map(|i| if k >> i & 1 == 1 { 1 } else { -1 })
                    .collect::<Vec<_>>(),
            )
            .unwrap();
            let mut w = vec![];
            for i in 1..=m {
                assert_eq!(s.light(i), -s.light(n - i));
                assert_eq!(s.light(i), s.light(n + i));
                assert_eq!(f64::from(s.light(i)), s.field(0., i as f64).unwrap()[1]);
                w.push(s.light(i));
            }
            assert_eq!(s.light(n), 0);
            *h.entry(w).or_insert(0usize) += 1;
        }
        assert_eq!(h.len(), 3usize.pow(m as u32));
        for (w, v) in h {
            assert_eq!(v, 2 << w.iter().filter(|&&x| x == 0).count())
        }
        assert_eq!(Echo::new(m, m, false).unwrap().accuracy(), 0.5);
        assert_eq!(Echo::new(m, m + 1, false).unwrap().accuracy(), 0.8125);
    }
}
#[test]
fn local_energy_can_cross_the_origin_before_a_lap() {
    let s = StringField::new(&[1, -1, -1, 1, 1, 1, 1]).unwrap();
    for t in [0., 0.23, 1.121, 3.4, 7.] {
        let mut total = 0.;
        for j in 0..700 {
            let x = j as f64 / 100.;
            let [a, b] = s.field(x, t).unwrap();
            total += (a * a + b * b) / 200.;
            let [c, d] = s.field(x, t + 7.).unwrap();
            assert!((a - c).abs() + (b - d).abs() < 1e-12);
        }
        assert!((s.energy() - total).abs() < 1e-12)
    }
    assert!(StringField::new(&[1, 1, 1, 1]).is_err());
    assert!(Echo::new(41, 1, false).is_err());
}
