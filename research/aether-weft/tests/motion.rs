use aether_weft::{Cell, Material::*, Ring, A, B, EMPTY, PAIR};

#[test]
fn every_small_collision_is_an_unlabelled_involution() {
    for x in 0..=9 {
        for y in 0..=9 {
            for z in 0..=5 {
                for w in 0..=5 {
                    let c = Cell::new([x, y, z, w]).unwrap();
                    assert_eq!(c.turn().turn(), c);
                    assert_eq!(c.turn().inverted(), c.inverted().turn());
                    assert_eq!(
                        (c.turn().count(), c.turn().light(), c.turn().energy2()),
                        (c.count(), c.light(), c.energy2())
                    );
                    let (idle, side) = c.turn().split();
                    assert_eq!(idle.join(side).unwrap().join(side).unwrap(), c.turn());
                    assert_eq!(c.active(), side != EMPTY);
                    if c.light() == 0 {
                        assert_eq!(c.turn(), c.inverted())
                    }
                }
            }
        }
    }
    assert_eq!(A.turn(), B);
    assert_ne!(A.third(), B.third());
    for v in [[65534, 0, 0, 1], [0, 65534, 1, 0], [0, 0, 65535, 0]] {
        let c = Cell::new(v).unwrap();
        assert_eq!(c.turn().turn(), c);
    }
    assert!(Cell::new([65535, 1, 0, 0]).is_err());
    assert!(Ring::uniform(&[Cell::new([65535, 0, 0, 0]).unwrap(), PAIR, EMPTY], Free).is_err());
    assert!("3.2.3.2.0".parse::<Cell>().is_err());
    assert!(Ring::prepare("aXb", Free).is_err());
}
#[test]
fn dark_release_is_a_discrete_laplacian() {
    let options = [
        A,
        B,
        PAIR,
        Cell::new([4, 0, 0, 2]).unwrap(),
        Cell::new([3, 1, 0, 1]).unwrap(),
        EMPTY,
    ];
    for a in options {
        for b in options {
            for c in options {
                let set = [a, b, c];
                let r = set.map(|s| {
                    let [_, _, z, w] = s.counts();
                    2 * (i32::from(w % 2) - i32::from(z % 2))
                });
                let s = Ring::uniform(&set, Free).unwrap();
                assert!(s.dark());
                assert_eq!(s.step().light()[1], r[1] - (r[0] + r[2]) / 2);
            }
        }
    }
}
#[test]
fn complete_state_returns_through_blackout_without_a_switch() {
    let a = Ring::prepare("abab", Free).unwrap();
    let s = a.step();
    assert_eq!(s.light(), [4, -4, 4, -4]);
    assert_eq!(s.step(), a.inverted().unwrap());
    assert_eq!(s.step().step().step(), a);
    assert_eq!(a.orbit(4).unwrap().period(), 4);
    assert!(a.orbit(3).is_err());
    let mut d = Ring::prepare("qqh.q", Free).unwrap();
    for _ in 0..10 {
        assert_eq!(d, d.inverted().unwrap());
        assert!(d.dark());
        d = d.step()
    }
    assert_eq!(
        Ring::prepare("abab", Through).unwrap().step().light(),
        [-4, 4, -4, 4]
    );
}
#[test]
fn symmetries_and_the_first_rotating_states() {
    let mut taking = 0;
    let mut cw = 0;
    for i in 0..128 {
        let c: Vec<_> = (0..7)
            .map(|k| if i >> k & 1 == 0 { A } else { B })
            .collect();
        let s = Ring::uniform(&c, Free).unwrap();
        let path = s.orbit(24).unwrap();
        for x in path.states() {
            assert_eq!(x.balance(), s.balance());
            assert_eq!(x.step().reflected(), x.reflected().step());
            assert_eq!(x.step().inverted().unwrap(), x.inverted().unwrap().step());
            assert_eq!(x.step().shifted(1), x.shifted(1).step());
        }
        let skew = (0..7).all(|k| s.shifted(k) != s.reflected());
        assert_eq!(skew, path.drift().is_some());
        if let Some((dt, j)) = path.drift() {
            taking += 1;
            cw += usize::from(j == 1);
            assert_eq!((path.entry(), path.period(), dt, j.abs()), (2, 21, 3, 1));
            for t in 0..=24 {
                assert_eq!(
                    path.at(t).light().iter().filter(|&&a| a == 4).count(),
                    usize::from(t % 3 == 1)
                );
            }
        }
    }
    assert_eq!((taking, cw), (28, 14));
}

#[test]
fn a_change_in_stride_decides_the_fate_of_the_old_dark_packet() {
    let a = A.join(A).unwrap();
    let b = B.join(B).unwrap();
    let start = Ring::uniform(&[a, b, a, b], Free).unwrap();
    assert_eq!(start.step(), start);
    let old = start.stride().unwrap();
    assert_eq!(old.light(), [8, -8, 8, -8]);
    assert_eq!(old.stride().unwrap(), start.inverted().unwrap());
    assert_eq!(old.balance(), start.balance());
    assert!(Ring::prepare("ahq", Clasp).unwrap().stride().is_err());
}
