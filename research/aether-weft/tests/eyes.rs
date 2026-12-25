use aether_weft::{
    Cell,
    Material::{Clasp, Compare},
    Pocket, Ring, A, B, EMPTY, HEAD, PAIR,
};
fn seed(n: usize, a: Cell, b: Cell, law: aether_weft::Material) -> Ring {
    let mut c = vec![PAIR; n];
    c[0] = A;
    c[1] = a;
    c[n - 1] = b;
    Ring::uniform(&c, law).unwrap()
}
#[test]
fn one_eye_creates_a_circuit_a_second_locks_it() {
    for n in 3..=40 {
        let s = seed(n, HEAD, PAIR, Clasp);
        let mut x = s.clone();
        let mut v = seed(n, EMPTY, PAIR, Clasp);
        let mut no = seed(n, PAIR, PAIR, Clasp);
        let both = seed(n, HEAD, HEAD, Clasp).contact().unwrap();
        assert_eq!(both, both.step());
        assert_eq!(both.tied2(), 20);
        assert!(!both.dark());
        assert!(both.contact().is_err());
        no = no.contact().unwrap();
        assert_eq!(no.active(), vec![1, n - 1]);
        assert!(no.contact().is_err());
        assert_eq!(s.energy2(), (2 * n + 12) as u32);
        assert_eq!(v.energy2(), (2 * n + 2) as u32);
        for t in 0..4 * n {
            let k = t % n;
            assert_eq!(x.active(), vec![(n - k) % n]);
            assert_eq!(x.tied2(), if k == 0 { 0 } else { 10 });
            assert_eq!(x.balance(), s.balance());
            assert_eq!(x.step(), x.contact().unwrap());
            assert_eq!(
                x.reflected().contact().unwrap(),
                x.contact().unwrap().reflected()
            );
            assert_eq!(
                x.inverted().unwrap().contact().unwrap(),
                x.contact().unwrap().inverted().unwrap()
            );
            assert_eq!(x.light(), v.light());
            assert_eq!(
                x.light()[0],
                if (t / n) % 2 == 0 { 1 } else { -1 }
                    * match k {
                        0 => 0,
                        1 => 2,
                        _ => 1,
                    }
            );
            if k == 0 {
                assert_eq!(
                    x,
                    if (t / n) % 2 == 0 {
                        s.clone()
                    } else {
                        s.inverted().unwrap()
                    }
                )
            }
            if k > 0 {
                assert_eq!(x.sites()[1].mobile(), v.sites()[1].mobile())
            }
            x = x.contact().unwrap();
            v = v.contact().unwrap();
        }
    }
}
#[test]
fn the_comparison_leaves_a_real_residue() {
    for n in [3, 4, 7, 18] {
        let mut x = seed(n, HEAD, PAIR, Compare);
        let mut plain = seed(n, HEAD, PAIR, Clasp);
        for t in 0..n * 5 {
            assert_eq!(x.light(), plain.light());
            assert_eq!(x.energy2(), plain.energy2());
            assert_eq!(x.contact().unwrap(), x.step());
            if t != 0 && t % n == 0 {
                assert!(matches!(x.sites()[1].pocket(), Pocket::Heavy(_)));
                assert_eq!(x.tied2(), 8);
                assert_eq!(x.sites()[1].mobile(), PAIR);
            }
            assert!(!x.sites()[1].pocket().parallel());
            x = x.contact().unwrap();
            plain = plain.contact().unwrap();
        }
        assert_eq!(x.sites()[0].mobile(), B);
    }
}
